use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(
            TAP,
            add_any_color(1).only_for(ManaRestriction::INSTANT_OR_SORCERY_SPELLS),
            "{T}: Add one mana of any color. Spend this mana only to cast an instant or sorcery spell.",
        ),
        ability(
            cost("{5}{U}").and(TAP),
            effects::target_player_mills::<3>,
            "{5}{U}, {T}: Target player mills three cards. (They put the top three cards of their library into their graveyard.)",
        )
        .targets(&[targets::PLAYER]),
    ],
    ..oracle::PELARGIR_SURVIVOR
};
