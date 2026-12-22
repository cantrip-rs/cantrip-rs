use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Said: "Return target instant or sorcery card from your graveyard to your hand." (CR 115.1, 608.2b): the card must still be in
/// your graveyard as Said resolves, else nothing returns.
pub static SAID: CardDef = CardDef {
    spell: spell(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD], effects::return_first_target_to_hand),
    ..oracle::SAID
};

/// "Tap up to two target creatures. Those creatures don't untap during their controller's next untap step." (CR 701.26a, 502.3,
/// 611.2a, 608.2b): the targets still legal as Done resolves are tapped together, then each gets the skipped untap step, which
/// lasts until the next untap step of that creature's own controller (CR 611.2a). With no target chosen, nothing happens.
fn tap_and_keep_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    g.tap_together(&creatures);
    g.end_sentence();
    instruction(g, |g| {
        for &creature in &creatures {
            g.add_effect(item.object, creature, EffectKind::DoesntUntap, Duration::DuringItsControllersNextUntapStep);
        }
    });
    Ok(())
}

/// Done: tap up to two target creatures and keep them tapped through their controllers' next untap steps.
pub static DONE: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], tap_and_keep_tapped),
    ..oracle::DONE
};

pub static CARD: CardDef = CardDef { split: Some((&SAID, &DONE)), ..oracle::SAID_DONE };

pub static EXTRA: &[&CardDef] = &[&SAID, &DONE];
