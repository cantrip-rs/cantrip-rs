use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], library::choose_name_exile_top_six_reveal_until_name_to_hand),
    ..oracle::DEMONIC_CONSULTATION
};
