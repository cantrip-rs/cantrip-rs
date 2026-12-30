use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{B}, Sacrifice another creature: Target player mills three cards" (CR 118.3, 701.21, 701.17a): the creature sacrificed is
        // another one, so the Lord itself may not pay.
        ability(cost("{B}").and(sacrifice(1, targets::filters::another_creature)), effects::target_player_mills::<3>, "{B}, Sacrifice another creature: Target player mills three cards.")
            .targets(&[targets::PLAYER]),
        // "Pay 1 life: Add {C}. Spend this mana only to cast a spell from your graveyard" (CR 106.6, 119.4): the same restriction as
        // Rootcoil Creeper's, paid with life instead of {T}.
        mana_ability(life(1), add(Mana::C).only_for(ManaRestriction::SPELLS_FROM_YOUR_GRAVEYARD), "Pay 1 life: Add {C}. Spend this mana only to cast a spell from your graveyard."),
    ],
    ..oracle::LORD_OF_THE_FORSAKEN
};
