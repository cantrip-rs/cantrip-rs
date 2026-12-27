use cantrip_api::*;
use cantrip_mechanics::{lands, tokens, untapped_subtype_you_control};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(cost("{1}, {T}"), add_any_color(1), "{1}, {T}: Add one mana of any color."),
        // The tapped Gate can't be Heap Gate itself, which {T} has tapped: one object can't pay both parts (CR 118.3, 602.2b).
        ability(
            cost("{1}, {T}").and(tap_untapped(1, untapped_subtype_you_control::<{ lands::sub(Subtype::Gate) }>)),
            tokens::create_a_treasure,
            "{1}, {T}, Tap an untapped Gate you control: Create a Treasure token.",
        ),
    ],
    ..oracle::HEAP_GATE
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
