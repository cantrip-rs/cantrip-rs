use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Tap [it]. It doesn't untap during its controller's next untap step." (CR 701.26a, 611.2a, 502.3), as both halves say.
fn tap_and_keep_tapped(g: &mut dyn Game, item: &StackItem, creature: ObjectId) {
    g.tap(creature);
    g.add_effect(item.object, creature, EffectKind::DoesntUntap, Duration::DuringItsControllersNextUntapStep);
}

/// The creature the damage was dealt to, if it is still on the battlefield (CR 400.7).
fn tap_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    if targets::permanent(g, creature) {
        tap_and_keep_tapped(g, item, creature);
    }
    Ok(())
}

/// The Adventure, Rage of Winter: "Tap target creature. It doesn't untap during its controller's next untap step." (CR 701.26a)
fn rage_of_winter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    tap_and_keep_tapped(g, item, creature);
    Ok(())
}

pub static RAGE_OF_WINTER_CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], rage_of_winter),
    ..oracle::RAGE_OF_WINTER
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_A_CREATURE,
        tap_that_creature,
        "Whenever this creature deals combat damage to a creature, tap that creature. It doesn't untap during its controller's next untap step.",
    )],
    adventure: Some(&RAGE_OF_WINTER_CARD),
    ..oracle::QUEEN_OF_ICE
};

pub static EXTRA: &[&CardDef] = &[&RAGE_OF_WINTER_CARD];
