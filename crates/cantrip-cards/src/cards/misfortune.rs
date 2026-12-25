use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "You put a +1/+1 counter on each creature you control and gain 4 life."
fn yours_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    effects::counters_on_creatures_you_control(g, you, CounterKind::PlusOne, 1);
    g.gain_life(you, 4);
    Ok(())
}

/// "You put a -1/-1 counter on each creature that player controls and Misfortune deals 4 damage to that player" (CR 700.2e): the
/// opponent who chose the mode, who is no target.
fn theirs_shrink(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = item.opponent_choosing else { return Ok(()) };
    effects::counters_on_creatures_you_control(g, opponent, CounterKind::MinusOne, 1);
    g.damage(item.object, Target::Player(opponent), 4);
    Ok(())
}

/// "An opponent chooses one -" (CR 700.2e): as the spell is cast, the opponent being one of your choice.
static MODAL: ModalDef = modes(&[
    mode(yours_grow, "You put a +1/+1 counter on each creature you control and gain 4 life."),
    mode(theirs_shrink, "You put a -1/-1 counter on each creature that player controls and Misfortune deals 4 damage to that player."),
])
.an_opponent_chooses();

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::MISFORTUNE };
