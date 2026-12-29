use cantrip_api::*;
use cantrip_mechanics::{effects, select, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you may sacrifice another creature. When you do, ..." (CR 701.21a, 603.12, 608.2d): the
/// creature is chosen as the ability resolves, and only a sacrifice that happened makes the reflexive ability.
fn sacrifice_another_to_destroy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_sacrifice_when_you_do(g, item, select::another_creature_permanents(select::up_to(1)))
}

/// Lifelink is the core's. "When this creature dies, return target creature card with mana value 3 or less from your graveyard
/// to the battlefield." (CR 700.4, 115.1, 202.3): the card itself is one if it is a creature card of that mana value there
/// (a creature card that became a copy of this, the ruling); no "another".
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            sacrifice_another_to_destroy,
            "When this creature enters, you may sacrifice another creature. When you do, destroy target creature an opponent controls.",
        ),
        triggered(
            triggers::THIS_DIES,
            effects::return_first_target_to_battlefield,
            "When this creature dies, return target creature card with mana value 3 or less from your graveyard to the battlefield.",
        )
        .targets(&[targets::CREATURE_CARD_WITH_MANA_VALUE_3_OR_LESS_IN_YOUR_GRAVEYARD]),
    ],
    delayed: &[delayed_trigger(effects::destroy_first_target, "When you do, destroy target creature an opponent controls.")
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::CAVALIER_OF_NIGHT
};
