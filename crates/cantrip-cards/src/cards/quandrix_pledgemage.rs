use cantrip_api::*;
use cantrip_mechanics::{effects::plus_one_counter_on_this, triggers::MAGECRAFT};
use cantrip_oracle as oracle;

/// "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, put a +1/+1 counter on this creature." (CR 207.2c, 603.2, 122.1)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(MAGECRAFT, plus_one_counter_on_this, "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, put a +1/+1 counter on this creature.")],
    ..oracle::QUANDRIX_PLEDGEMAGE
};
