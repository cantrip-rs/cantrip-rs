use cantrip_api::*;
use cantrip_mechanics::{effects, escalate, targets};
use cantrip_oracle as oracle;

/// "Target creature gains hexproof and indestructible until end of turn" (CR 702.11, 702.12).
fn hexproof_and_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::gain_hexproof_and_indestructible_until_end_of_turn(g, item.object, creature);
    Ok(())
}

/// Escalate (CR 702.120): {G} for each mode chosen beyond the first.
const MODES: &[ModeDef] = &[
    mode(effects::destroy_first_target, "Destroy target artifact.").targets(&[targets::ARTIFACT]),
    mode(effects::destroy_first_target, "Destroy target enchantment.").targets(&[targets::ENCHANTMENT]),
    mode(hexproof_and_indestructible, "Target creature gains hexproof and indestructible until end of turn.")
        .targets(&[targets::CREATURE]),
];

static MODAL: ModalDef = escalate::modal(MODES, Cost::mana(mana("{G}")));

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::COLLECTIVE_RESISTANCE };
