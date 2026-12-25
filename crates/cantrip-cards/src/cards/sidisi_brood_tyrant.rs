use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Whenever Sidisi enters or attacks, mill three cards." (CR 701.17a)
        triggered(
            triggers::THIS_ENTERS_OR_ATTACKS,
            effects::you_mill::<3>,
            "Whenever Sidisi enters or attacks, mill three cards.",
        ),
        // "Whenever one or more creature cards are put into your graveyard from your library, create a 2/2 black Zombie creature
        // token." (CR 603.2c, 603.10): one token per batch of milled creature cards, however many arrive together.
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::creature_cards_put_into_your_graveyard_from_your_library),
            tokens::create_zombies::<1>,
            "Whenever one or more creature cards are put into your graveyard from your library, create a 2/2 black Zombie creature token.",
        )
        .once_per_batch(),
    ],
    ..oracle::SIDISI_BROOD_TYRANT
};
