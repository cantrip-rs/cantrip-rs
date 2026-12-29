use cantrip_api::*;
use cantrip_mechanics::{same_name, targets, tokens};
use cantrip_oracle as oracle;

/// "Exile target creature and all other creatures its controller controls with the same name as that creature" (CR 201.2, 608.2h): the
/// target and every other creature the player who controls it now controls with its name are exiled at once; a creature with no name, one
/// that is face down, takes no other with it. "That player investigates for each nontoken creature exiled this way" (CR 701.16a): what
/// was exiled is counted, tokens left out, and each is an investigation of its own by the player who controlled the target. A target
/// that is no longer legal exiles nothing (CR 608.2b).
fn exile_same_name_then_investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let that_player = g.controller(target);
    let mut exiled = vec![target];
    for &id in g.state().battlefield() {
        if id != target && g.controller(id) == that_player && g.chars(id).is(CardType::Creature) && same_name(g, target, id) {
            exiled.push(id);
        }
    }
    let nontoken = g.exile_all(&exiled).into_iter().filter(|&id| !g.obj(id).token && g.obj(id).zone.is(ZoneKind::Exile)).count();
    for _ in 0..nontoken {
        tokens::investigate(g, that_player)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], exile_same_name_then_investigate),
    ..oracle::DECLARATION_IN_STONE
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
