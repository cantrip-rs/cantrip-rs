use cantrip_api::*;
use cantrip_mechanics::statics::have_hexproof;
use cantrip_mechanics::statics::itself_while_untapped;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, itself_while_untapped, have_hexproof, "This creature has hexproof as long as it's untapped. (It can't be the target of spells or abilities your opponents control.)"),
    ],
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
    ],
    ..oracle::PARADISE_DRUID
};
