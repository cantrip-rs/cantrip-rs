use cantrip_api::*;
use cantrip_mechanics::{copy, triggers};
use cantrip_oracle as oracle;

/// "If a triggered ability of a colorless spell you control or another colorless permanent you control triggers, that
/// ability triggers an additional time." (CR 603.2d): the ability's source colorless (CR 105.2c) as it is when the ability
/// triggers (as it last existed for one that looks back), and either a spell on the stack under this enchantment's
/// controller ("when you cast this spell", cascade: CR 113.6k) or a permanent other than this one under its controller - so
/// this enchantment's own copy ability is not repeated by itself, though a second Echoes repeats it (the rulings). A card
/// in another zone, an emblem and a delayed triggered ability are no spell and no permanent (`Triggering::permanent`).
fn colorless_spell_or_another_colorless_permanent_you_control(
    q: &dyn Query,
    asker: &Asker,
    _: &Event,
    triggering: &Triggering,
) -> bool {
    let spell = !triggering.permanent && q.obj(triggering.source).zone.is(ZoneKind::Stack);
    let permanent = triggering.permanent && triggering.source != asker.source;
    triggering.controller == asker.controller && (spell || permanent) && q.chars(triggering.source).colors.is_empty()
}

/// "Whenever you cast a colorless spell" (CR 603.2, 105.2c), about the spell cast, so the copy is of that spell.
fn you_cast_a_colorless_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::colorless_spell_you_cast(q, me, event)?;
    let Event::SpellCast { spell, .. } = event else { return None };
    Fired::about(Target::Object(*spell))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_colorless_spell),
        copy::copy_the_cast_spell,
        "Whenever you cast a colorless spell, copy it. You may choose new targets for the copy. (A copy of a permanent spell becomes a token.)",
    )],
    additional_triggers: &[colorless_spell_or_another_colorless_permanent_you_control],
    ..oracle::ECHOES_OF_ETERNITY
};
