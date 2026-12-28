use cantrip_api::*;
use cantrip_mechanics::{effects, lands, tokens, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Tap three untapped Zombies you control" is a cost that taps permanents, not the {T} symbol, so Zombies that came under
/// your control this turn can be tapped, Cryptbreaker among them (CR 302.6, the ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}{B}").and(TAP).and(discard_cards(1)),
            tokens::create_zombies::<1>,
            "{1}{B}, {T}, Discard a card: Create a 2/2 black Zombie creature token.",
        ),
        ability(
            tap_untapped(3, untapped_subtype_you_control::<{ lands::sub(Subtype::Zombie) }>),
            effects::draw_a_card_and_lose_1_life,
            "Tap three untapped Zombies you control: You draw a card and lose 1 life.",
        ),
    ],
    ..oracle::CRYPTBREAKER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
