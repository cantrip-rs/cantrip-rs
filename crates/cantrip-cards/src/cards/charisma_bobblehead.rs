use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "{4}, {T}: Create X 1/1 white Soldier creature tokens, where X is the number of Bobbleheads you control. Activate only as a
/// sorcery." (CR 608.2h, 602.5d): X is counted once, as the ability resolves (the ruling), this artifact among them.
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        ability(
            cost("{4}, {T}"),
            |g, item| tokens::create_x_where_x_is_the_number_you_control(g, item, &tokens::SOLDIER, Subtype::Bobblehead),
            "{4}, {T}: Create X 1/1 white Soldier creature tokens, where X is the number of Bobbleheads you control. Activate only as a sorcery.",
        )
        .sorcery_speed(),
    ],
    ..oracle::CHARISMA_BOBBLEHEAD
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
