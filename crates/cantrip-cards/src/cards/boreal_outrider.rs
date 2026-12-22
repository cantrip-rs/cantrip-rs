use cantrip_api::*;
use cantrip_mechanics::next_creature_counter::{ENTERS_WITH_A_COUNTER, give_the_spell_a_counter};
use cantrip_oracle as oracle;

/// "{S} of any of that spell's colors was spent to cast it" (CR 106.3, 107.4h, 202.2): mana a snow source produced, of a color the spell
/// is on the stack, on any part of its total cost (the 2021-02-05 ruling).
fn snow_mana_of_its_colors_was_spent(q: &dyn Query, spell: ObjectId) -> bool {
    let colors = q.chars(spell).colors;
    q.history().this_turn().iter().any(|r| {
        matches!(r.event, Event::ManaSpent { on, cast: true, mana, kinds, .. }
            if on == spell && kinds.has(SourceKind::Snow) && colors.iter().any(|c| mana.get(c.mana()) > 0))
    })
}

/// "Whenever you cast a creature spell, if {S} of any of that spell's colors was spent to cast it" (CR 603.4): about that spell. The
/// payment is over before the trigger, so the "if" asked as it triggers holds as it resolves.
fn you_cast_a_creature_spell_with_snow_mana_of_its_colors(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::SpellCast { spell, player, .. }
            if player == me.controller && q.chars(spell).is(CardType::Creature) && snow_mana_of_its_colors_was_spent(q, spell) =>
        {
            Fired::about(Target::Object(spell))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_creature_spell_with_snow_mana_of_its_colors),
        give_the_spell_a_counter,
        "Whenever you cast a creature spell, if {S} of any of that spell's colors was spent to cast it, that creature enters with an additional +1/+1 counter on it.",
    )],
    granted_replacements: &[ENTERS_WITH_A_COUNTER.text("that creature enters with an additional +1/+1 counter on it.")],
    ..oracle::BOREAL_OUTRIDER
};
