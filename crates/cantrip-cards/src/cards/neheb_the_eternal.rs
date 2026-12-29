use cantrip_api::*;
use cantrip_mechanics::{afflict, history, triggers};
use cantrip_oracle as oracle;

/// "Add {R} for each 1 life your opponents have lost this turn" (CR 119.3, 106.4): the life lost by each opponent this turn,
/// counted as the ability resolves, whatever they gained, and by an opponent who has left the game too.
fn add_red_for_each_life_opponents_lost(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lost: u32 = history::life_lost_by_opponents_this_turn(g.state(), g.history(), item.controller);
    g.add_mana(item.controller, Mana::R, lost);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        afflict::trigger::<3>("Afflict 3 (Whenever this creature becomes blocked, defending player loses 3 life.)"),
        triggered(
            triggers::EACH_OF_YOUR_POSTCOMBAT_MAIN_PHASES,
            add_red_for_each_life_opponents_lost,
            "At the beginning of each of your postcombat main phases, add {R} for each 1 life your opponents have lost this turn.",
        ),
    ],
    ..oracle::NEHEB_THE_ETERNAL
};
