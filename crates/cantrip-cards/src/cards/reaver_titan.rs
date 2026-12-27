use cantrip_api::*;
use cantrip_mechanics::{crew::crew, effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Protection from mana value 3 or less" (CR 702.16a, 202.3, layer 6).
fn protection_from_mana_value_3_or_less(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.protect_from_mana_values(ManaValueSet::at_least(4).others());
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::itself, protection_from_mana_value_3_or_less, "Void Shields — Protection from mana value 3 or less")],
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            effects::damage_each_opponent_n::<5>,
            "Gatling Blaster — Whenever this Vehicle attacks, it deals 5 damage to each opponent.",
        ),
        crew(4, "Crew 4 (Tap any number of creatures you control with total power 4 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::REAVER_TITAN
};
