use cantrip_api::*;
use cantrip_mechanics::{effects, history, library, select, triggers};
use cantrip_oracle as oracle;

const UP_TO_ONE_CREATURE_CARD: Selection = Selection::of(select::up_to(1), &[select::CREATURE, select::mana_value_at_most(3)]).called("creature");

/// "... if you've completed a dungeon": the "if" is not an intervening one (CR 603.4), so it is asked only as the ability resolves.
fn return_a_creature_card_with_a_completed_dungeon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if history::completed_a_dungeon(g, item.controller) {
        library::return_a_card_from_your_graveyard_to_the_battlefield(g, item, UP_TO_ONE_CREATURE_CARD)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::venture_into_the_dungeon, "When Barrowin enters, venture into the dungeon."),
        triggered(
            triggers::THIS_ATTACKS,
            return_a_creature_card_with_a_completed_dungeon,
            "Whenever Barrowin attacks, return up to one creature card with mana value 3 or less from your graveyard to the battlefield if you've completed a dungeon.",
        ),
    ],
    ..oracle::BARROWIN_OF_CLAN_UNDURR
};
