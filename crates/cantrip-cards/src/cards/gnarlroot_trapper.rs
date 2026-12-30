use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "{T}: Target attacking Elf you control gains deathtouch until end of turn." (CR 702.2, 611.2a): an Elf read through the
/// card's words (CR 612.2) that is attacking and that you control. An Elf that is not attacking is no legal target.
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(
            TAP.and(life(1)),
            add(Mana::G).only_for(ManaRestriction::Subtypes(SubtypeSpells { creature: true, ..SubtypeSpells::of(Subtype::Elf) })),
            "{T}, Pay 1 life: Add {G}. Spend this mana only to cast an Elf creature spell.",
        ),
        ability(
            TAP,
            effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Deathtouch]).0 }>,
            "{T}: Target attacking Elf you control gains deathtouch until end of turn. (Any amount of damage it deals to a creature is enough to destroy it.)",
        )
        .targets(&[target(targets::attacking_creature_of_subtype_you_control::<{ lands::sub(Subtype::Elf) }>)]),
    ],
    ..oracle::GNARLROOT_TRAPPER
};
