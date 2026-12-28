use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, library, werewolves};
use cantrip_oracle as oracle;

/// "Creature spells you cast cost {1} less to cast." (CR 601.2f).
fn creature_spells_cost_1_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    cost_reduction::spells_you_cast(q, source, player, costed, CardType::Creature, 1)
}

pub static BACK: CardDef = CardDef {
    cost_changes: &[creature_spells_cost_1_less],
    abilities: &[werewolves::TRANSFORM_AFTER_TWO_SPELLS],
    ..oracle::KRALLENHORDE_HOWLER
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{2}{G}"),
            library::look_for_a_creature_rest_on_the_bottom_in_any_order::<3>,
            "{2}{G}: Look at the top three cards of your library. You may reveal a creature card from among them and put it into your hand. Put the rest on the bottom of your library in any order.",
        ),
        werewolves::TRANSFORM_AFTER_NO_SPELLS,
    ],
    back: Some(&BACK),
    ..oracle::DUSKWATCH_RECRUITER
};
