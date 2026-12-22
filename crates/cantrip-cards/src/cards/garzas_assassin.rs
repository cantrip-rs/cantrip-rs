use cantrip_api::*;
use cantrip_mechanics::{effects, recover, targets};
use cantrip_oracle as oracle;

/// "Target nonblack creature" (CR 115.1, 105.2): a creature without the color the ability's own text names (CR 612).
fn nonblack_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if !q.chars(id).colors.has(q.words(asker.source).color(Color::Black)))
}

/// "Pay half your life, rounded up", read as the ability resolves (CR 107.1a, 119.4).
fn half_your_life(g: &dyn Game, player: PlayerId) -> Cost {
    let life = g.state().player(player).life;
    Cost::pay_life(((life + 1) / 2).max(0) as u32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(SACRIFICE_THIS, effects::destroy_first_target, "Sacrifice this creature: Destroy target nonblack creature.")
            .targets(&[target(nonblack_creature)]),
        recover::ability(
            |g, item| {
                let cost = half_your_life(g, item.controller);
                recover::pay_or_exile(g, item, cost)
            },
            "Recover\u{2014}Pay half your life, rounded up. (When another creature is put into your graveyard from the battlefield, you may pay half your life, rounded up. If you do, return this card from your graveyard to your hand. Otherwise, exile this card.)",
        ),
    ],
    ..oracle::GARZAS_ASSASSIN
};
