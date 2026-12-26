use cantrip_api::*;
use cantrip_mechanics::graveyards;
use cantrip_oracle as oracle;

pub static CARD: CardDef =
    CardDef { spell: spell(&[], graveyards::put_all_creature_cards_from_all_graveyards_onto_the_battlefield), ..oracle::RISE_OF_THE_DARK_REALMS };
