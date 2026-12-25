use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "X is the number of spells you've cast this turn" (CR 107.3), counted as the ability resolves (CR 608.2h). The controller's
/// casts count; an opponent's spells and copies (never cast, CR 707.10) do not.
fn x_spells_you_cast_this_turn(g: &mut dyn Game, item: &StackItem) -> u32 {
    g.history().casts_by(item.controller).count() as u32
}

/// "Scry X." (CR 701.22a)
fn scry_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = x_spells_you_cast_this_turn(g, item);
    effects::scry(g, item, x as usize)
}

/// "Gnostro deals X damage to target creature." (CR 120.3, 608.2b)
fn deals_x_damage_to_target_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = x_spells_you_cast_this_turn(g, item);
    g.damage(item.object, Target::Object(creature), x);
    Ok(())
}

/// "You gain X life." (CR 119.3)
fn gain_x_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = x_spells_you_cast_this_turn(g, item);
    g.gain_life(item.controller, x as i32);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(scry_x, "Scry X."),
    mode(deals_x_damage_to_target_creature, "Gnostro deals X damage to target creature.").targets(&[targets::CREATURE]),
    mode(gain_x_life, "You gain X life."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_ability(
        TAP,
        &MODAL,
        "{T}: Choose one. X is the number of spells you've cast this turn.\n• Scry X.\n• Gnostro deals X damage to target creature.\n• You gain X life.",
    )],
    ..oracle::GNOSTRO_VOICE_OF_THE_CRAGS
};
