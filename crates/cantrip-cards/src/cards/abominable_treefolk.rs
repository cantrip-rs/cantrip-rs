use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Abominable Treefolk's power and toughness are each equal to the number of snow permanents you control" (CR 604.3, 613.4a):
/// every snow permanent its controller has, itself included, read through the layers applied so far (CR 205.4g).
fn snow_permanents_you_control(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let snow = lands::count_you_control(q, source, &|c| c.supertypes.snow);
    chars.power = Some(snow);
    chars.toughness = Some(snow);
}

/// "Tap target creature an opponent controls. That creature doesn't untap during its controller's next untap step" (CR 701.26a, 502.3).
fn tap_and_keep_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::tap_targets_and_keep_them_tapped(g, item);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        tap_and_keep_tapped,
        "When this creature enters, tap target creature an opponent controls. That creature doesn't untap during its controller's next untap step.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    statics: &[characteristic_defining(
        Layer::PtDefine,
        snow_permanents_you_control,
        "Abominable Treefolk's power and toughness are each equal to the number of snow permanents you control.",
    )
    .lost_pt(0, 0)],
    ..oracle::ABOMINABLE_TREEFOLK
};
