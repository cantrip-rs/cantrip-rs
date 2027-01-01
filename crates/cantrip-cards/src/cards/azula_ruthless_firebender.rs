use cantrip_api::*;
use cantrip_mechanics::{effects, firebending, history, triggers};
use cantrip_oracle as oracle;

/// "You may discard a card. Then you get an experience counter for each player who discarded a card this turn." (CR 701.9a,
/// 122.1, 608.2h): each player who has discarded this turn, by any means, you among them if you just did, and one who has left the
/// game since (CR 800.4i).
fn discard_then_experience(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    effects::may_discard_a_card(g, item)?;
    g.end_sentence();
    let discarded = std::iter::once(you).chain(g.state().opponents_ever(you)).filter(|&p| history::cards_discarded_this_turn(g, p) > 0).count();
    g.give_experience(you, discarded as u32);
    Ok(())
}

/// "Until end of turn, Azula gets +1/+1 for each experience counter you have and gains menace." (CR 611.2a, 613.4c): counted
/// once, as the ability resolves.
fn grow_by_experience(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = g.state().player(item.controller).experience() as i32;
    effects::this_gets_and_gains(g, item, n, n, Keyword::Menace)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        firebending::trigger::<1>("Firebending 1 (Whenever this creature attacks, add {R}. This mana lasts until end of combat.)"),
        triggered(
            triggers::THIS_ATTACKS,
            discard_then_experience,
            "Whenever Azula attacks, you may discard a card. Then you get an experience counter for each player who discarded a card this turn.",
        ),
        ability(
            cost("{2}{B}"),
            grow_by_experience,
            "{2}{B}: Until end of turn, Azula gets +1/+1 for each experience counter you have and gains menace.",
        ),
    ],
    ..oracle::AZULA_RUTHLESS_FIREBENDER
};
