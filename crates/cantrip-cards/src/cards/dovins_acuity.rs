use cantrip_api::*;
use cantrip_mechanics::effects::{gain_life_then_draw, may_return_this_to_hand};
use cantrip_mechanics::history::cast_during_your_main_phase;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Whenever you cast an instant spell during your main phase" (CR 601.2i, 603.2): the phase is part of the trigger event, so it is
/// asked only as the spell becomes cast. Either main phase of the controller's own turn counts (CR 505.1).
fn you_cast_an_instant_during_your_main_phase(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. }
            if *player == me.controller && q.chars(*spell).is(CardType::Instant) && cast_during_your_main_phase(q, me) == 1 =>
        {
            Fired::about(Target::Object(*spell))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, gain_life_then_draw::<2, 1>, "When this enchantment enters, you gain 2 life and draw a card."),
        triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_an_instant_during_your_main_phase),
            may_return_this_to_hand,
            "Whenever you cast an instant spell during your main phase, you may return this enchantment to its owner's hand.",
        ),
    ],
    ..oracle::DOVINS_ACUITY
};
