use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

const SNOW: Supertypes = Supertypes { basic: false, legendary: false, snow: true, world: false };

/// "Target nonsnow permanent" (CR 115.1, 205.4g), judged again as the spell resolves (CR 608.2b).
fn nonsnow_permanent(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::PERMANENT.filter)(q, asker, t) && matches!(t, Target::Object(id) if !q.chars(id).supertypes.snow)
}

/// "Target snow permanent" (CR 115.1, 205.4g).
fn snow_permanent(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::PERMANENT.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).supertypes.snow)
}

/// The mode's change to its target until end of turn (CR 613.1d, 205.4b: its other supertypes stay), then "draw a card at the beginning
/// of the next turn's upkeep" (CR 603.7), which follows either mode.
fn change_then_draw_next_upkeep(g: &mut dyn Game, item: &StackItem, change: EffectKind) -> Result<(), Suspend> {
    if let Some(permanent) = targets::object(g, item, 0) {
        g.add_effect(item.object, permanent, change, Duration::EndOfTurn);
    }
    g.delayed_trigger(
        DelayedWhen::StepOfNextTurn { step: Step::Upkeep, of: None },
        item.object,
        item.controller,
        AbilityRef::delayed(item.ability.card, 0),
        Target::None,
    );
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(|g, item| change_then_draw_next_upkeep(g, item, EffectKind::AddSupertypes(SNOW)), "Target nonsnow permanent becomes snow until end of turn.")
        .targets(&[target(nonsnow_permanent)]),
    mode(|g, item| change_then_draw_next_upkeep(g, item, EffectKind::LoseSupertypes(SNOW)), "Target snow permanent isn't snow until end of turn.")
        .targets(&[target(snow_permanent)]),
]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    delayed: &[delayed_trigger(|g, item| effects::draw(g, item, 1), "Draw a card at the beginning of the next turn's upkeep.")],
    ..oracle::THERMAL_FLUX
};
