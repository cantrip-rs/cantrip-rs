use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers::creature_card_leaves_your_graveyard};
use cantrip_oracle as oracle;

/// "Whenever one or more creature cards leave your graveyard, create a 2/2 black Zombie creature token." One trigger for the cards
/// that leave together (once per batch), and one Zombie however many left, as Desecrated Tomb.
/// "{3}{B}, {T}, Sacrifice two creatures: Return target creature card from your graveyard to the battlefield with a finality
/// counter on it. Activate only as a sorcery." (CR 701.21a, 122.1).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, creature_card_leaves_your_graveyard),
            tokens::create_zombies::<1>,
            "Whenever one or more creature cards leave your graveyard, create a 2/2 black Zombie creature token.",
        )
        .once_per_batch(),
        ability(
            cost("{3}{B}, {T}").and(sacrifice(2, targets::filters::creature)),
            effects::return_first_target_to_battlefield_with_counters::<{ CounterKind::Finality as usize }, 1>,
            "{3}{B}, {T}, Sacrifice two creatures: Return target creature card from your graveyard to the battlefield with a finality counter on it. Activate only as a sorcery.",
        )
        .sorcery_speed()
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::GRIM_REAPERS_SCYTHE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
