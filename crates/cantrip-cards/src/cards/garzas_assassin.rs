use cantrip_api::*;
use cantrip_mechanics::{effects, half_life_rounded_up, recover, targets};
use cantrip_oracle as oracle;

/// "Target nonblack creature" (CR 115.1, 105.2): a creature without the color the ability's own text names (CR 612).
fn nonblack_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if !q.chars(id).colors.has(q.words(asker.source).color(Color::Black)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(SACRIFICE_THIS, effects::destroy_first_target, "Sacrifice this creature: Destroy target nonblack creature.")
            .targets(&[target(nonblack_creature)]),
        recover::ability(
            |g, item| {
                let cost = half_life_rounded_up(g, item.controller);
                recover::pay_or_exile(g, item, cost)
            },
            "Recover\u{2014}Pay half your life, rounded up. (When another creature is put into your graveyard from the battlefield, you may pay half your life, rounded up. If you do, return this card from your graveyard to your hand. Otherwise, exile this card.)",
        ),
    ],
    ..oracle::GARZAS_ASSASSIN
};
