use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, time_travel::time_travel};
use cantrip_oracle as oracle;

/// Coward: "Target creature can't block this turn and becomes a Coward in addition to its other types until end of turn. Time
/// travel." (CR 509.1b, 205.1b, 701.56a): the one target illegal, nothing of it is done (CR 608.2b).
fn coward(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        g.add_effect(item.object, creature, EffectKind::CantBlock, Duration::EndOfTurn);
        effects::becomes_subtype_until_end_of_turn(g, item.object, creature, Subtype::Coward);
    });
    g.end_sentence();
    time_travel(g, item)
}

/// Killer: "Killer deals 3 damage to target creature and each other creature that shares a creature type with it." (CR 120.4,
/// 205.3m): all at once, the types read as it resolves; no damage at all if the target is illegal (CR 608.2b).
fn killer(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let types = g.chars(creature).subtypes;
    let damage: Vec<_> = effects::creatures_on_the_battlefield(g)
        .into_iter()
        .filter(|&id| id == creature || statics::shares_creature_type(types, g.chars(id).subtypes))
        .map(|id| (item.object, Target::Object(id), 3))
        .collect();
    g.damage_together(&damage);
    Ok(())
}

pub static COWARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], coward), ..oracle::COWARD };

pub static KILLER: CardDef = CardDef { spell: spell(&[targets::CREATURE], killer), ..oracle::KILLER };

pub static CARD: CardDef = CardDef { split: Some((&COWARD, &KILLER)), ..oracle::COWARD_KILLER };

pub static EXTRA: &[&CardDef] = &[&COWARD, &KILLER];
