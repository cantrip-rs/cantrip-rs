use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Gain control of all creatures with [power] until end of turn. Untap those creatures. They gain haste until end of turn."
/// (CR 613.1b, 611.2a, 611.2c, 702.10). The creatures are those on the battlefield as the spell resolves (CR 608.2c) whose power
/// passes `power_ok`; a creature with no power is left out. They are taken, untapped and given haste together
/// (`effects::gain_control_untap_and_haste_until_end_of_turn`), so the effects reach just those creatures, not one that enters
/// later in the turn (CR 611.2c).
fn steal_creatures_with_power(g: &mut dyn Game, item: &StackItem, power_ok: fn(i32) -> bool) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = effects::creatures_on_the_battlefield(g)
        .into_iter()
        .filter(|&id| g.chars(id).power.is_some_and(power_ok))
        .collect();
    effects::gain_control_untap_and_haste_until_end_of_turn(g, item, &creatures);
    Ok(())
}

/// "Choose one —" (CR 700.2): the mode is chosen as the spell is cast; the power threshold is part of the mode's own words.
static MODAL: ModalDef = modes(&[
    // Gain control of all creatures with power 4 or greater until end of turn. Untap those creatures. They gain haste.
    mode(|g, item| steal_creatures_with_power(g, item, |power| power >= 4), "Gain control of all creatures with power 4 or greater until end of turn. Untap those creatures. They gain haste until end of turn."),
    // Gain control of all creatures with power 3 or less until end of turn. Untap those creatures. They gain haste.
    mode(|g, item| steal_creatures_with_power(g, item, |power| power <= 3), "Gain control of all creatures with power 3 or less until end of turn. Untap those creatures. They gain haste until end of turn."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::MOB_RULE };
