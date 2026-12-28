use cantrip_api::*;
use cantrip_mechanics::{effects, statics};
use cantrip_oracle as oracle;

/// "Whenever you cast a spell that shares a creature type with this creature" (CR 603.2, 205.3m): "you" is the creature's
/// controller, and the spell and the creature are compared as they are when the spell is cast.
fn spell_sharing_a_creature_type_you_cast(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. }
            if *player == me.controller && statics::shares_creature_type(q.chars(*spell).subtypes, q.chars(me.source).subtypes) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        when_asked(EventMask::SPELL_CAST, spell_sharing_a_creature_type_you_cast),
        effects::draw_a_card,
        "Whenever you cast a spell that shares a creature type with this creature, draw a card. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)],
    statics: &[static_ability(
        Layer::Ability,
        statics::commander_creatures_you_own,
        statics::grant_delayed_ability,
        "Commander creatures you own have \"Whenever you cast a spell that shares a creature type with this creature, draw a card. This ability triggers only once each turn.\"",
    )],
    ..oracle::FOLK_HERO
};
