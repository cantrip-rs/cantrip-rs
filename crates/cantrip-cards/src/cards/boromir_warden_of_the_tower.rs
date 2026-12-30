use cantrip_api::*;
use cantrip_mechanics::{effects, spent, the_ring};
use cantrip_oracle as oracle;

/// "Creatures you control gain indestructible until end of turn. The Ring tempts you." (CR 611.2c, 702.12, 701.54a).
fn creatures_gain_indestructible_then_the_ring_tempts_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Indestructible]).0 }>(g, item)?;
    the_ring::the_ring_tempts_you(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, spent::an_opponent_casts_a_spell_without_spending_mana),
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
