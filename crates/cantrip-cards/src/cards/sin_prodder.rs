use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{top_of_library, triggers};
use cantrip_oracle as oracle;

const PUT_IN_GRAVEYARD: Question = Question::new(
    "HaveSinProdderPutRevealedCardIntoGraveyard",
    "have {source}'s controller put the revealed card into their graveyard?",
    "If you do, it deals damage to you equal to that card's mana value",
    "Put it into the graveyard",
    "Don't",
)
.no_default();

/// "Reveal the top card of your library. Any opponent may have you put that card into your graveyard. If a player does, this
/// creature deals damage to that player equal to that card's mana value. Otherwise, put that card into your hand." (CR 101.4,
/// 608.2c, 608.2h): each opponent is asked in turn order starting after you, and the first yes ends it (the ruling). The mana
/// value is the card's as it was revealed. An empty library reveals nothing and asks nobody.
fn reveal_and_offer(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(()) };
    let value = g.mana_value(top);
    g.begin_effect_reveal(you, &[top]);
    let opponents: Vec<PlayerId> = g.state().turn_order_from(you).filter(|&p| g.state().opponents(you).any(|o| o == p)).collect();
    for opponent in opponents {
        if ask_may(g, opponent, item.object, Purpose::Ask(&PUT_IN_GRAVEYARD))? {
            g.put_into_graveyard(&[top]);
            g.end_effect_reveal(&[top]);
            g.damage(item.object, Target::Player(opponent), value);
            return Ok(());
        }
    }
    g.return_to_hand_revealed(&[top]);
    g.end_effect_reveal(&[top]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        reveal_and_offer,
        "At the beginning of your upkeep, reveal the top card of your library. Any opponent may have you put that card into your graveyard. If a player does, this creature deals damage to that player equal to that card's mana value. Otherwise, put that card into your hand.",
    )],
    ..oracle::SIN_PRODDER
};
