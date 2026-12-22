use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {3}." (CR 701.6, 118.12).
pub static REDUCE: CardDef = CardDef {
    spell: spell(&[targets::SPELL], effects::counter_first_target_unless_pays::<3>),
    ..oracle::REDUCE
};

/// "Up to three target lands don't untap during their controller's next untap step." (CR 502.3, 611.2a): each land still
/// legal as this resolves is held through the next untap step of whoever controls it then (the Frost Titan and Tamiyo,
/// the Moon Sage rulings), so a land that changes hands before that step is held by its new controller's step.
fn lands_dont_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands = targets::legal_objects(g, item);
    instruction(g, |g| {
        for &land in &lands {
            g.add_effect(item.object, land, EffectKind::DoesntUntap, Duration::DuringItsControllersNextUntapStep);
        }
    });
    Ok(())
}

pub static RUBBLE: CardDef = CardDef {
    spell: spell(&[targets::LAND.between(0, 3)], lands_dont_untap),
    ..oracle::RUBBLE
};

pub static CARD: CardDef = CardDef {
    split: Some((&REDUCE, &RUBBLE)),
    ..oracle::REDUCE_RUBBLE
};

pub static EXTRA: &[&CardDef] = &[&REDUCE, &RUBBLE];
