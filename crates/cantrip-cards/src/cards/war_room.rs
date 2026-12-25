use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{3}, {T}, Pay life equal to the number of colors in your commanders' color identity: Draw a card." is activated only
/// by a player who has a commander: the ruling is that with none the ability can't be activated at all (CR 903.4f).
fn you_have_a_commander(q: &dyn Query, asker: &Asker) -> bool {
    q.commander_color_identity(asker.controller).is_some()
}

/// The life part of the cost (CR 118.3, 119.4, 601.2h by way of 602.2b): one life for each color in the commanders'
/// combined color identity (CR 903.4a), none for a colorless identity. It is paid with {3} and {T}, so a player with less
/// life can't activate it.
fn life_for_each_color_in_the_identity(q: &dyn Query, asker: &Asker, _: Costed, _: &[Target]) -> CostDelta {
    let identity = q.commander_color_identity(asker.controller).unwrap_or(ColorSet::NONE);
    CostDelta::life(identity.iter().count() as u32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{3}, {T}"),
            |g, item| effects::draw(g, item, 1),
            "{3}, {T}, Pay life equal to the number of colors in your commanders' color identity: Draw a card.",
        )
        .condition(you_have_a_commander)
        .cost_change(life_for_each_color_in_the_identity),
    ],
    ..oracle::WAR_ROOM
};
