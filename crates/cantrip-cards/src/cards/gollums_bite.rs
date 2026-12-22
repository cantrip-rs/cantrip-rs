use cantrip_api::*;
use cantrip_mechanics::{effects, targets, the_ring};
use cantrip_oracle as oracle;

/// "Target creature gets -2/-2 until end of turn" (CR 611.2a, 608.2b). "{3}{B}, Exile this card from your graveyard: The Ring tempts
/// you. Activate only as a sorcery." (CR 602.2, 113.6, 701.54): the graveyard ability is an ordinary activated ability of the card in
/// the graveyard (CR 113.6), sorcery speed, and its cost exiles the card.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<-2, -2>),
    abilities: &[
        ability(cost("{3}{B}").and(EXILE_THIS), the_ring::the_ring_tempts_you, "{3}{B}, Exile this card from your graveyard: The Ring tempts you. Activate only as a sorcery.")
            .from(ZoneKind::Graveyard)
            .sorcery_speed(),
    ],
    ..oracle::GOLLUMS_BITE
};
