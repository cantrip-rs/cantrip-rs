use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Another creature or an enchantment": "another" is said of the creature alone, so this creature, where it is an enchantment too
/// (Enchanted Evening), may be sacrificed as one (CR 118.3, 701.21a).
fn another_creature_or_an_enchantment(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    targets::filters::enchantment(q, asker, id) || (id != asker.source && targets::filters::creature(q, asker, id))
}

/// "Whenever you sacrifice a permanent, this creature gets +2/+0 until end of turn." (CR 603.2c, 701.21a, 611.2a): each permanent
/// sacrificed together with others triggers it again.
///
/// "{2}, Sacrifice another creature or an enchantment: This creature gains first strike until end of turn." (CR 118.3, 602.2b,
/// 701.21a, 702.7): the sacrifice is part of the cost, paid while the ability is activated, together with the {2}.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_SACRIFICE_A_PERMANENT,
            effects::this_gets::<2, 0>,
            "Whenever you sacrifice a permanent, this creature gets +2/+0 until end of turn.",
        ),
        ability(
            cost("{2}").and(sacrifice(1, another_creature_or_an_enchantment)),
            effects::this_gains_first_strike,
            "{2}, Sacrifice another creature or an enchantment: This creature gains first strike until end of turn.",
        ),
    ],
    ..oracle::SLAUGHTER_PRIEST_OF_MOGIS
};
