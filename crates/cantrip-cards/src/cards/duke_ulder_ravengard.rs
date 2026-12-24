use cantrip_api::*;
use cantrip_mechanics::{effects, myriad, targets, triggers::BEGINNING_OF_YOUR_COMBAT};
use cantrip_oracle as oracle;

/// "Another target creature you control gains haste and myriad until end of turn" (CR 611.2a, 702.10, 702.116a): one sentence, so
/// one instruction (`Game::one_instruction`). Haste is the usual effect. Myriad is this card's delayed ability number 1
/// (`myriad::TRIGGER`), given to the creature until the cleanup step and fixed to it as this resolves (CR 611.2c); its token exile
/// is the card's delayed ability 0 (`myriad::EXILE`). Nothing is gained if the target is no longer legal as this resolves (CR 608.2b).
fn gains_haste_and_myriad(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Haste]).0 }>(g, item)?;
        let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
        let this = g.obj(item.object).card;
        g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(this, 1)), Duration::EndOfTurn);
        Ok(())
    })
}

pub static CARD: CardDef = CardDef {
    // The granted myriad: its exile (delayed 0) and its trigger (delayed 1), as Legion Loyalty lists them.
    delayed: &[myriad::EXILE, myriad::TRIGGER],
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        gains_haste_and_myriad,
        "At the beginning of combat on your turn, another target creature you control gains haste and myriad until end of turn.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    ..oracle::DUKE_ULDER_RAVENGARD
};
