use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever an instant or sorcery spell is cast during your turn" (CR 603.2, 601.2i): any player's. The ability carries "1 plus
/// the number of instant and sorcery spells cast before that spell this turn": every player's, countered ones too, a copy never
/// (CR 707.10), and no spell cast after that one (the rulings).
fn instant_or_sorcery_cast_during_your_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if q.state().turn.active != me.controller {
        return None;
    }
    let fired = triggers::player_casts_an_instant_or_sorcery_spell(q, me.source, event)?;
    let spell = fired.subject.object()?;
    let before = (q.history().casts())
        .take_while(|c| c.spell != spell)
        .filter(|c| c.is(CardType::Instant) || c.is(CardType::Sorcery))
        .count() as u32;
    Some(Fired { data: [before + 1, 0], ..fired })
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, instant_or_sorcery_cast_during_your_turn),
        effects::damage_first_target_that_much,
        "Whenever an instant or sorcery spell is cast during your turn, this artifact deals damage to any target equal to 1 plus the number of instant and sorcery spells cast before that spell this turn.",
    )
    .targets(&[targets::ANY])],
    ..oracle::SENTINEL_TOWER
};
