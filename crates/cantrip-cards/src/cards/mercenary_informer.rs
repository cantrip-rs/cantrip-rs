use cantrip_api::*;
use cantrip_mechanics::{lands, library, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{W}"),
        library::put_first_target_on_the_bottom,
        "{2}{W}: Put target nontoken Mercenary on the bottom of its owner's library.",
    )
    .targets(&[target(targets::nontoken_permanent_of_subtype::<{ lands::sub(Subtype::Mercenary) }>)])],
    targeting_rules: &[targets::cant_be_target_of_color_from_sources_of_it::<{ Color::Black as u8 }>()],
    ..oracle::MERCENARY_INFORMER
};
