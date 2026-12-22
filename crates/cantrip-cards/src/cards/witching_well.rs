use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::scry_two, "When this artifact enters, scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)"),
        ability(
            cost("{3}{U}").and(SACRIFICE_THIS),
            |g, item| effects::draw(g, item, 2),
            "{3}{U}, Sacrifice this artifact: Draw two cards.",
        ),
    ],
    ..oracle::WITCHING_WELL
};
