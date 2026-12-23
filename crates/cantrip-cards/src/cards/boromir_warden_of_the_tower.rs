use cantrip_api::*;
use cantrip_mechanics::{effects, the_ring};
use cantrip_oracle as oracle;

/// "Whenever an opponent casts a spell, if no mana was spent to cast it" (CR 603.2, 603.4, 601.2h), about the spell: mana spent on any
/// of its costs counts, an additional or alternative cost's too, and a spell copied onto the stack was not cast. What was spent is
/// settled as the spell is cast, so the "if" is asked here once.
fn an_opponent_casts_a_spell_without_spending_mana(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::SpellCast { spell, player, .. } if q.state().opponents(me.controller).any(|o| o == player) && q.obj(spell).spent.total() == 0 => {
            Fired::about(Target::Object(spell))
        }
        _ => None,
    }
}

/// "Creatures you control gain indestructible until end of turn. The Ring tempts you." (CR 611.2c, 702.12, 701.54a).
fn creatures_gain_indestructible_then_the_ring_tempts_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Indestructible]).0 }>(g, item)?;
    the_ring::the_ring_tempts_you(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, an_opponent_casts_a_spell_without_spending_mana),
            effects::counter_subject_spell,
            "Whenever an opponent casts a spell, if no mana was spent to cast it, counter that spell.",
        ),
        ability(
            SACRIFICE_THIS,
            creatures_gain_indestructible_then_the_ring_tempts_you,
            "Sacrifice Boromir: Creatures you control gain indestructible until end of turn. The Ring tempts you.",
        ),
    ],
    ..oracle::BOROMIR_WARDEN_OF_THE_TOWER
};
