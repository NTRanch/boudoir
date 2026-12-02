//! Gate controls for the `garment-behaviour/1` reader
//! (Lane GC, item C1): the class vocabulary, the per-class
//! route law, and the freeze discipline. Every refusal names
//! its code; the planted violations below are the positive
//! controls — a reader that accepts them has no gate.

use garment_build::behaviour::{BehaviourClass, BehaviourDoc};
use garment_build::inputs::{load_unpinned, verify_freeze};
use garment_build::GwbResult;

fn parse(text: &str) -> GwbResult<BehaviourDoc> {
    BehaviourDoc::parse(load_unpinned(text)?)
}

fn expect_code<T>(result: GwbResult<T>, code: &str) {
    match result {
        Ok(_) => panic!("expected refusal {code}, got success"),
        Err(e) => assert_eq!(e.code, code, "wrong refusal: {e}"),
    }
}

const PRIMA: &str = include_str!("../fixtures/prima-behaviour.json");
const WRENNA: &str = include_str!("../fixtures/wrenna-behaviour.json");

#[test]
fn prima_fixture_is_fitted_flex() {
    let doc = parse(PRIMA).unwrap();
    assert_eq!(doc.template_id, "prima-outfit-ivory-blouse");
    assert_eq!(doc.default.class, BehaviourClass::FittedFlex);
    // No panel overrides and no correctives authored yet:
    // bone-follow alone is the fitted-flex statement of record.
    assert!(doc.panels.is_empty());
    assert!(doc.corrective_channels().is_empty());
    assert_eq!(doc.behaviour_of("skirt").class, BehaviourClass::FittedFlex);
    let m = doc.material.as_ref().expect("material block");
    assert_eq!(m.treatment, "toon-gloss/1");
}

#[test]
fn wrenna_fixture_overrides_carry_the_worn_set() {
    let doc = parse(WRENNA).unwrap();
    assert_eq!(doc.template_id, "wrenna-outfit-white-dress");
    assert_eq!(
        doc.behaviour_of("dress_bodice").class,
        BehaviourClass::FittedFlex
    );
    assert_eq!(
        doc.behaviour_of("linen_shorts").class,
        BehaviourClass::FittedFlex
    );
    // An unlisted panel falls back to the garment default.
    assert_eq!(doc.behaviour_of("dress_skirt").class, doc.default.class);
}

#[test]
fn fixture_freeze_verifies_and_tamper_refuses() {
    let loaded = load_unpinned(PRIMA).unwrap();
    let freeze = loaded.freeze.clone();
    let ok = verify_freeze(PRIMA, &freeze, "behaviour document").unwrap();
    assert_eq!(ok.freeze, freeze);
    let tampered = PRIMA.replacen("fitted-flex", "fitted-flez", 1);
    expect_code(
        verify_freeze(&tampered, &freeze, "behaviour document"),
        "GWB-FREEZE",
    );
}

#[test]
fn wrong_format_is_refused_input_kind() {
    expect_code(
        parse(
            r#"{"format":"garment-template/1","id":"x","template":"t","default":{"class":"rigid","anchor_joint":"Head"}}"#,
        ),
        "GWB-INPUT-KIND",
    );
}

#[test]
fn unknown_class_is_refused() {
    expect_code(
        parse(
            r#"{"format":"garment-behaviour/1","id":"x","template":"t","default":{"class":"jelly"}}"#,
        ),
        "GWB-BEHAVIOUR",
    );
}

#[test]
fn rigid_without_anchor_is_refused() {
    expect_code(
        parse(
            r#"{"format":"garment-behaviour/1","id":"x","template":"t","default":{"class":"rigid"}}"#,
        ),
        "GWB-BEHAVIOUR",
    );
}

#[test]
fn rigid_with_correctives_is_refused() {
    expect_code(
        parse(
            r#"{"format":"garment-behaviour/1","id":"x","template":"t","default":{"class":"rigid","anchor_joint":"Head","correctives":[{"channel":"Cloth_X","driver_joint":"Head","angle_lo_deg":0.0,"angle_hi_deg":30.0}]}}"#,
        ),
        "GWB-BEHAVIOUR",
    );
}

#[test]
fn loose_without_bake_is_refused() {
    // The D-1397 control: a loose panel that names no frozen
    // bake is a promise of runtime simulation, which this
    // crate's law does not ship.
    expect_code(
        parse(
            r#"{"format":"garment-behaviour/1","id":"x","template":"t","default":{"class":"loose"}}"#,
        ),
        "GWB-BEHAVIOUR",
    );
}

#[test]
fn loose_with_bake_parses() {
    let doc = parse(r#"{"format":"garment-behaviour/1","id":"x","template":"t","default":{"class":"loose","bake":{"source":"blender-cloth-bake","artefact_sha256":"0000000000000000000000000000000000000000000000000000000000000000","frame_start":0,"frame_end":72,"channels":["Cloth_Skirt_Sway"]}}}"#)
        .unwrap();
    assert_eq!(doc.default.class, BehaviourClass::Loose);
    let bake = doc.default.bake.as_ref().unwrap();
    assert_eq!(bake.channels, vec!["Cloth_Skirt_Sway".to_string()]);
}

#[test]
fn fitted_flex_with_bake_is_refused() {
    expect_code(
        parse(
            r#"{"format":"garment-behaviour/1","id":"x","template":"t","default":{"class":"fitted-flex","bake":{"source":"blender-cloth-bake","artefact_sha256":"0000000000000000000000000000000000000000000000000000000000000000","frame_start":0,"frame_end":72,"channels":["C"]}}}"#,
        ),
        "GWB-BEHAVIOUR",
    );
}

#[test]
fn inverted_corrective_range_is_refused() {
    expect_code(
        parse(
            r#"{"format":"garment-behaviour/1","id":"x","template":"t","default":{"class":"fitted-flex","correctives":[{"channel":"Cloth_Elbow_L","driver_joint":"LeftForeArm","angle_lo_deg":90.0,"angle_hi_deg":10.0}]}}"#,
        ),
        "GWB-BEHAVIOUR",
    );
}

#[test]
fn corrective_channels_are_named_in_order() {
    let doc = parse(r#"{"format":"garment-behaviour/1","id":"x","template":"t","default":{"class":"fitted-flex","correctives":[{"channel":"Cloth_A","driver_joint":"Spine2","angle_lo_deg":0.0,"angle_hi_deg":20.0}]},"panels":[{"panel":"sleeve_l","class":"fitted-flex","correctives":[{"channel":"Cloth_B","driver_joint":"LeftArm","angle_lo_deg":0.0,"angle_hi_deg":45.0}]}]}"#)
        .unwrap();
    assert_eq!(doc.corrective_channels(), vec!["Cloth_A", "Cloth_B"]);
    assert_eq!(doc.behaviour_of("sleeve_l").correctives.len(), 1);
}

#[test]
fn material_out_of_range_is_refused() {
    expect_code(
        parse(
            r#"{"format":"garment-behaviour/1","id":"x","template":"t","default":{"class":"fitted-flex"},"material":{"treatment":"toon-gloss/1","sheen":{"color":[1.0,1.0,1.0],"roughness":1.5},"gloss_roughness":0.4}}"#,
        ),
        "GWB-BEHAVIOUR",
    );
}

#[test]
fn duplicate_panel_classification_is_refused() {
    expect_code(
        parse(
            r#"{"format":"garment-behaviour/1","id":"x","template":"t","default":{"class":"fitted-flex"},"panels":[{"panel":"skirt","class":"fitted-flex"},{"panel":"skirt","class":"rigid","anchor_joint":"Hips"}]}"#,
        ),
        "GWB-BEHAVIOUR",
    );
}
