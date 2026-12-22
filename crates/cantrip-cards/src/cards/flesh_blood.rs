use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

/// "Exile target creature card from a graveyard. Put X +1/+1 counters on target creature, where X is the power of the card you
/// exiled." (CR 122.1, 608.2c): X is the card's power as the spell resolves, before it is exiled. Nothing is exiled and no
/// counters are put if the card is no longer a legal target (CR 608.2b); with the creature illegal, the card is still exiled.
fn flesh(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let x = g.chars(card).power.unwrap_or(0).max(0);
    g.exile(card);
    if let Some(creature) = targets::object(g, item, 1)
        && x > 0
    {
        g.add_counters(creature, CounterKind::PlusOne, x);
    }
    Ok(())
}

/// "Target creature you control deals damage equal to its power to any target." (CR 120.3, 608.2h, 608.2b): the creature is the
/// source, so its abilities apply; its power is read as the spell resolves, and nothing is dealt if the target is illegal.
fn blood(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let power = fight::damage_equal_to_power(g, creature);
    if power > 0 && g.target_legal(item, 1) {
        g.damage(creature, g.state().target(item, 1), power);
    }
    Ok(())
}

pub static FLESH: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_A_GRAVEYARD, targets::CREATURE], flesh),
    ..oracle::FLESH
};

pub static BLOOD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::ANY], blood),
    ..oracle::BLOOD
};

/// "Fuse (You may cast one or both halves of this card from your hand.)" (CR 702.102).
pub static CARD: CardDef = CardDef {
    split: Some((&FLESH, &BLOOD)),
    fuse: true,
    ..oracle::FLESH_BLOOD
};

pub static EXTRA: &[&CardDef] = &[&FLESH, &BLOOD];
