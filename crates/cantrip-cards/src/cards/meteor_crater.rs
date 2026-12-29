use cantrip_api::*;
use cantrip_mechanics::vivid;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // With no colored permanent under its controller's control the color is undefined, and no mana is added (CR 106.5, whose example
    // is this card).
    abilities: &[mana_ability(TAP, add_any_color(1), "{T}: Choose a color of a permanent you control. Add one mana of that color.")
        .colors_from(|q, asker| vivid::colors(q, asker.controller))],
    ..oracle::METEOR_CRATER
};
