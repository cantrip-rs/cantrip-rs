use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, lands, statics};
use cantrip_oracle as oracle;

/// "The first Dragon spell you cast each turn costs {2} less to cast" (CR 601.2f, 118.7): `source` is the commander that has the
/// ability, and "you" its controller; "Dragon" is read as this enchantment's text has the word (CR 612.2).
fn first_dragon_costs_two_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let dragon = lands::word(q, source, lands::sub(Subtype::Dragon));
    cost_reduction::first_spell_you_cast_each_turn(q, source, player, costed, 2, |spell| spell.has_subtype(dragon))
}

pub static CARD: CardDef = CardDef {
    delayed: &[granted_cost_change(first_dragon_costs_two_less, "The first Dragon spell you cast each turn costs {2} less to cast.")],
    statics: &[static_ability(
        Layer::Ability,
        statics::commander_creatures_you_own,
        statics::grant_delayed_ability,
        "Commander creatures you own have \"The first Dragon spell you cast each turn costs {2} less to cast.\"",
    )],
    ..oracle::ACOLYTE_OF_BAHAMUT
};
