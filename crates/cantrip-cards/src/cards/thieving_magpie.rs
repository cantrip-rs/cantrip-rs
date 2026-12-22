use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying (This creature can't be blocked except by creatures with flying or reach.)",
    ],
    abilities: &[
        triggered(
        when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_opponent),
        |g, item| effects::draw(g, item, 1),
        "Whenever this creature deals damage to an opponent, draw a card.",
    ),
    ],
    ..oracle::THIEVING_MAGPIE
};
