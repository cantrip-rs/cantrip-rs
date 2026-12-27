use cantrip_api::*;
use cantrip_mechanics::{effects, prevention};
use cantrip_oracle as oracle;

/// "You gain 1 life for each creature your opponents control. Prevent all damage that would be dealt to you this turn."
/// (CR 119.3, 608.2h, 615.1): the creatures are counted as this resolves; the prevention is about you alone.
fn control_the_riot(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let theirs = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.controller(id) != you).count();
    g.gain_life(you, theirs as i32);
    g.end_sentence();
    prevention::this_turn(g, item, Target::Player(you), 0, Shield::All);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], control_the_riot),
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent all damage that would be dealt to you this turn.")],
    ..oracle::RIOT_CONTROL
};
