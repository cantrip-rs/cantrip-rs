use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "You may cast Spirit spells as though they had flash" (CR 601.3b): its controller's Spirit spells, judged as each is cast, from
/// whatever zone they are cast from. "Spirit" is a word of this card's text (CR 612), so the subtype is read from its source.
fn spirit_spell_you_cast(q: &dyn Query, asker: &Asker, spell: ObjectId, caster: PlayerId) -> bool {
    caster == asker.controller && q.chars(spell).has_subtype(q.words(asker.source).subtype(Subtype::Spirit))
}

/// "Whenever you cast a creature spell during an opponent's turn" (CR 603.2, 601.2i): a creature spell its controller casts while
/// the active player is another player, judged as it is cast.
fn creature_spell_during_an_opponents_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = event else { return None };
    if *player == me.controller && q.chars(*spell).is(CardType::Creature) && q.state().turn.active != me.controller {
        Fired::PLAIN
    } else {
        None
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, creature_spell_during_an_opponents_turn),
        effects::tap_targets,
        "Whenever you cast a creature spell during an opponent's turn, tap up to one target creature.",
    )
    .targets(&[up_to_one(targets::creature_filter)])],
    flash_rules: &[spirit_spell_you_cast],
    ..oracle::BREATH_OF_THE_SLEEPLESS
};
