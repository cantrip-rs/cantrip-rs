use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

/// "Choose a creature at random. You gain control of that creature until end of turn. Untap it. It gains haste until end of turn. Then
/// destroy all other creatures." (CR 611.2a, 613.1b, 701.8a): any creature on the battlefield, no target. The others are the creatures
/// there once the winner is taken.
fn lottery(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    let Some(winner) = library::random_of(g, &creatures) else { return Ok(()) };
    g.end_sentence();
    effects::gain_control_of_untap_haste(g, item, winner, Duration::EndOfTurn);
    g.end_sentence();
    let others: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| id != winner).collect();
    g.destroy_all(&others);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], lottery),
    ..oracle::THE_NIPTON_LOTTERY
};
