use cantrip_api::*;
use cantrip_mechanics::{effects, targets, top_of_library, triggers};
use cantrip_oracle as oracle;

const PUT: Question = Question::new("PutOntoBattlefield", "put the revealed card onto the battlefield?", "Otherwise it goes into your hand", "Battlefield", "Hand");

/// "Reveal the top card of your library. You may put that card onto the battlefield if it's a permanent card with mana value 3 or less.
/// Otherwise, put that card into your hand." (CR 701.20a, 110.4b, 303.4g): whenever it isn't put onto the battlefield, for any reason, it goes
/// to your hand (the ruling), an Aura with nothing to enchant among them.
fn reveal_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(()) };
    g.reveal(you, &[top]);
    g.end_sentence();
    let eligible = targets::is_permanent_card(&g.chars(top)) && g.mana_value(top) <= 3;
    if eligible && effects::ask_may_enter(g, you, item.object, &[(top, you)], Purpose::Ask(&PUT))? {
        g.put_onto_battlefield(top, you, false)?;
    }
    g.end_sentence();
    // A card that left the library is a new object, which this doesn't name (CR 400.7).
    g.return_to_hand_revealed(&[top]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        reveal_the_top_card,
        "When this creature dies, reveal the top card of your library. You may put that card onto the battlefield if it's a permanent card with mana value 3 or less. Otherwise, put that card into your hand.",
    )],
    ..oracle::MATTER_RESHAPER
};
