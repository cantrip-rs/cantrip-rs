use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // The creature card is exiled as part of the cost (CR 602.2b, 118.3): the ability is not offered while the controller's
        // graveyard holds no creature card, and the Robber is tapped as the cost is paid.
        ability(
            cost("{1}, {T}").and(exile_from_graveyard_of(1, filters::creature)),
            tokens::create_a_treasure,
            "{1}, {T}, Exile a creature card from your graveyard: Create a Treasure token.",
        ),
    ],
    ..oracle::VAULT_ROBBER
};

/// The Treasure token the ability makes.
pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
