use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(EXILE_THIS),
        tokens::create_a_treasure,
        "{2}, Exile this card from your graveyard: Create a Treasure token.",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::HALO_SCARAB
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
