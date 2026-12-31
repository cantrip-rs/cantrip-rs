use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_mechanics::statics::{attacks_each_combat_if_able, itself};
use cantrip_oracle as oracle;

/// "Darksteel Juggernaut's power and toughness are each equal to the number of artifacts you control." (CR 604.3, 613.4a):
/// characteristic-defining, so it applies in every zone; the Juggernaut is itself an artifact and counts itself.
fn power_and_toughness_are_artifacts_you_control(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = lands::count_you_control(q, source, &|c| c.is(CardType::Artifact));
    chars.power = Some(n);
    chars.toughness = Some(n);
}

pub static CARD: CardDef = CardDef {
    statics: &[
        characteristic_defining(
            Layer::PtDefine,
            power_and_toughness_are_artifacts_you_control,
            "Darksteel Juggernaut's power and toughness are each equal to the number of artifacts you control.",
        )
        .lost_pt(0, 0),
        static_ability(Layer::Ability, itself, attacks_each_combat_if_able, "This creature attacks each combat if able."),
    ],
    ..oracle::DARKSTEEL_JUGGERNAUT
};
