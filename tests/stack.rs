//! piaf, concordance, culvert and plumbob fit together: an EDID parsed by piaf, negotiated
//! by concordance and the chosen FRL rate trained by plumbob over culvert's client, each
//! type passed straight from one crate to the next.
//!
//! A change to one of these four that the others do not follow fails here. The other crates
//! are not used; CI checks that the build holds one version of each. What each step does is
//! tested in that crate. The sink is maquette's simulated one, and the EDID is written out
//! as raw bytes.

#![cfg(all(
    feature = "alloc",
    feature = "display-types",
    feature = "piaf",
    feature = "concordance",
    feature = "culvert",
    feature = "hdmi-hal",
    feature = "plumbob"
))]

use ashlar::concordance::{
    CableCapabilities, NegotiatorBuilder, SourceCapabilities, sink_capabilities_from_display,
};
use ashlar::culvert::Scdc;
use ashlar::display_types::cea861::HdmiForumFrl;
use ashlar::hdmi_hal::scdc::ScdcOverDdc;
use ashlar::piaf::{ExtensionLibrary, capabilities_from_edid, parse_edid};
use ashlar::plumbob::{FrlTrainer, TrainingConfig, TrainingOutcome};
use maquette::{Bench, SinkConfig};

/// A block's last byte: what makes its bytes sum to 0 modulo 256.
fn checksum(block: &mut [u8]) {
    let sum = block[..127].iter().fold(0u8, |sum, b| sum.wrapping_add(*b));
    block[127] = 0u8.wrapping_sub(sum);
}

/// An EDID for an HDMI 2.1 sink that takes 3840x2160 at 120 Hz over FRL.
fn edid() -> [u8; 256] {
    let mut edid = [0u8; 256];

    let base = &mut edid[..128];
    base[..8].copy_from_slice(&[0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00]);
    base[8..10].copy_from_slice(&[0x04, 0x21]); // manufacturer
    base[18..20].copy_from_slice(&[1, 3]); // EDID 1.3
    base[20] = 0x80; // digital input
    base[38..54].fill(0x01); // no standard timings
    for descriptor in base[54..126].chunks_exact_mut(18) {
        descriptor[3] = 0x10; // dummy descriptor
    }
    base[126] = 1; // one extension
    checksum(base);

    let data_blocks = [
        // Video data block: VIC 118, 3840x2160 at 120 Hz.
        &[0x41, 118][..],
        // HDMI VSDB (OUI 00-0C-03): physical address 1.0.0.0.
        &[0x65, 0x03, 0x0C, 0x00, 0x10, 0x00],
        // HF-VSDB (OUI C4-5D-D8): 600 MHz TMDS, SCDC present, FRL up to 12 Gbps on 4 lanes.
        &[0x67, 0xD8, 0x5D, 0xC4, 1, 120, 0x80, 0x60],
    ];
    let cta = &mut edid[128..];
    cta[..2].copy_from_slice(&[0x02, 3]); // CTA extension, revision 3
    let mut end = 4;
    for block in data_blocks {
        cta[end..end + block.len()].copy_from_slice(block);
        end += block.len();
    }
    cta[2] = u8::try_from(end).unwrap(); // where the data blocks end
    checksum(cta);

    edid
}

#[test]
fn a_parsed_sink_is_negotiated_and_trained() {
    let edid = edid();

    // piaf.
    let library = ExtensionLibrary::with_standard_handlers();
    let parsed = parse_edid(&edid, &library).unwrap();
    let display = capabilities_from_edid(&parsed, &library);

    // concordance.
    let (sink, _) = sink_capabilities_from_display(&display);
    let mut source = SourceCapabilities::default();
    source.max_tmds_clock = 600_000;
    source.max_frl_rate = HdmiForumFrl::Rate12Gbps4Lanes;
    let configs =
        NegotiatorBuilder::default().negotiate(&sink, &source, &CableCapabilities::unconstrained());
    let chosen = &configs
        .iter()
        .find(|c| {
            c.resolved.mode.width == 3840
                && c.resolved
                    .mode
                    .refresh_rate
                    .is_some_and(|r| r.as_f64() == 120.0)
        })
        .expect("4K120 is negotiated")
        .resolved;
    assert_ne!(
        chosen.frl_rate,
        HdmiForumFrl::NotSupported,
        "4K120 needs FRL"
    );

    // plumbob over culvert, against a simulated sink given the EDID's maximum FRL rate by
    // hand. The rate trained is concordance's, which may be below that maximum.
    let config = SinkConfig::new().with_max_frl_rate(Some(HdmiForumFrl::Rate12Gbps4Lanes));
    let bench: Bench = Bench::new(config, &edid).unwrap();
    let mut trainer = FrlTrainer::new(
        Scdc::new(ScdcOverDdc::new(bench.ddc()).expect("the bus takes SCDC transfers")),
        bench.phy(),
        bench.time(),
        bench.time(),
    );
    let trained = trainer
        .train_at_rate(chosen.frl_rate, &TrainingConfig::default())
        .unwrap();
    assert!(
        matches!(trained.outcome, TrainingOutcome::Success { achieved_rate, .. }
            if achieved_rate == chosen.frl_rate),
        "{:?}",
        trained.outcome
    );
}
