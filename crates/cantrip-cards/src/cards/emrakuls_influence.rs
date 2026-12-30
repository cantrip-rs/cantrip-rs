use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever you cast an Eldrazi creature spell with mana value 7 or greater" (CR 603.2, 601.2i, 202.3): a spell this ability's
/// controller casts (not a copy, CR 707.10) that is a creature with the Eldrazi subtype as it is on the stack, and whose mana
/// value there is 7 or more (the X chosen for it counts, CR 202.3e). A spell of mana value 6 does not qualify.
fn you_cast_an_eldrazi_creature_spell_of_mana_value_7_or_more(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. }
            if *player == me.controller
                && q.chars(*spell).is(CardType::Creature)
                && q.chars(*spell).has_subtype(q.words(me.source).subtype(Subtype::Eldrazi))
                && q.mana_value(*spell) >= 7 =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_an_eldrazi_creature_spell_of_mana_value_7_or_more),
        |g, item| effects::draw(g, item, 2),
        "Whenever you cast an Eldrazi creature spell with mana value 7 or greater, draw two cards.",
    )],
    ..oracle::EMRAKULS_INFLUENCE
};
