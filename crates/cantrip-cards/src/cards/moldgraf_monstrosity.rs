use cantrip_api::*;
use cantrip_mechanics::{effects, library, triggers};
use cantrip_oracle as oracle;

/// "Exile it, then return two creature cards at random from your graveyard to the battlefield." (CR 603.10a, 400.7, 101.4):
/// "it" is the card it became, if still in the graveyard; the two return whether it was exiled or not (the rulings), picked at
/// random among the creature cards there then, entering together.
fn exile_it_then_return_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    effects::exile_what_it_became(g, item.object);
    g.end_sentence();
    let mut creatures: Vec<ObjectId> = g.graveyard_of(you).iter().copied().filter(|&c| g.chars(c).is(CardType::Creature)).collect();
    let mut returning = Vec::new();
    while returning.len() < 2 {
        let Some(card) = library::random_of(g, &creatures) else { break };
        creatures.retain(|&other| other != card);
        returning.push((card, you, false, you));
    }
    g.put_all_onto_battlefield_by(&returning, &[])?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        exile_it_then_return_two,
        "When this creature dies, exile it, then return two creature cards at random from your graveyard to the battlefield.",
    )],
    ..oracle::MOLDGRAF_MONSTROSITY
};
