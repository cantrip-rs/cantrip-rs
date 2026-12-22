use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::combat;
use cantrip_mechanics::statics::{grant_delayed_ability, plus_pt};
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Can't be blocked this turn except by snow creatures" (CR 509.1b, 205.4g): `on` is the creature the effect is on.
fn except_by_snow_creatures(q: &dyn Query, on: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    on != attacker || q.chars(blocker).supertypes.snow
}

/// The granted ability is the enchanted creature's own (CR 113.6, 613.1f): "this creature" is that one, and its {S} is paid by
/// whoever controls it.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[ability(
        cost("{S}"),
        combat::this_gets_its_block_rule_this_turn,
        "{S}: This creature can't be blocked this turn except by snow creatures.",
    )],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 1>, "Enchanted creature gets +2/+1."),
        static_ability(
            Layer::Ability,
            attached_object,
            grant_delayed_ability,
            "Enchanted creature has \"{S}: This creature can't be blocked this turn except by snow creatures.\"",
        ),
    ],
    lasting_block_rules: &[LastingBlockRule { text: "Can't be blocked except by snow creatures", allows: except_by_snow_creatures }],
    ..oracle::RIME_TRANSFUSION
};
