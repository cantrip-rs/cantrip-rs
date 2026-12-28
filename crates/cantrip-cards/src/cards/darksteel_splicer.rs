use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature or another nontoken Phyrexian you control enters, create X 3/3 colorless Phyrexian Golem artifact
/// creature tokens, where X is the number of opponents you have." (CR 603.6a, 111.1). The count is read as the ability resolves.
///
/// "Golems you control have indestructible." (CR 613.1f, layer 6).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(
                EventMask::ZONE_CHANGE,
                triggers::this_or_another_nontoken_of_subtype_you_control_enters::<{ lands::sub(Subtype::Phyrexian) }>,
            ),
            |g, item| tokens::create_one_for_each_opponent(g, item, &tokens::PHYREXIAN_GOLEM),
            "Whenever this creature or another nontoken Phyrexian you control enters, create X 3/3 colorless Phyrexian Golem artifact creature tokens, where X is the number of opponents you have.",
        ),
    ],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_of_subtype::<{ lands::sub(Subtype::Golem) }>,
        statics::have_indestructible,
        "Golems you control have indestructible.",
    )],
    ..oracle::DARKSTEEL_SPLICER
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_GOLEM];
