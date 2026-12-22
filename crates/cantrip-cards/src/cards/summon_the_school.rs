use cantrip_api::*;
use cantrip_mechanics::{effects, lands, tokens, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Tap four untapped Merfolk you control: Return this card from your graveyard to your hand." The ability works only from the
/// graveyard (CR 113.6m). Any untapped Merfolk pays, a kindred permanent (CR 308.2) or one that arrived this turn included, since the
/// cost is not a creature's own {T} (CR 302.6).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_two_merfolk_wizards),
    abilities: &[ability(
        tap_untapped(4, untapped_subtype_you_control::<{ lands::sub(Subtype::Merfolk) }>),
        effects::return_this_to_hand,
        "Tap four untapped Merfolk you control: Return this card from your graveyard to your hand.",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::SUMMON_THE_SCHOOL
};

pub static EXTRA: &[&CardDef] = &[&tokens::MERFOLK_WIZARD];
