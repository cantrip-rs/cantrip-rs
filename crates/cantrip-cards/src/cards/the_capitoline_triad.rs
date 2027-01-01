use cantrip_api::pay::{Act, Does, PayRule, Take, Zones};
use cantrip_api::*;
use cantrip_mechanics::{statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each historic card in your graveyard." (CR 601.2f, 118.7a, 700.6): counted as the cost
/// is determined; only generic mana is reduced, and the mana value stays 10.
fn for_each_historic_card(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(q.graveyard_of(player).iter().filter(|&&card| triggers::is_historic(q, card)).count() as u32)
}

/// "Exile any number of historic cards from your graveyard with total mana value 30 or greater" (CR 602.1a, 118.3).
static EXILE_HISTORIC: PayRule = PayRule {
    does: Does::new(Act::Remove, Zones::GRAVEYARD, Zones::EXILE),
    takes: |q, p| {
        let historic: Vec<ObjectId> = p.graveyard(q).into_iter().filter(|&card| triggers::is_historic(q, card)).collect();
        Take::adding_up(historic, "mana value", p.n, |card| q.mana_value(card) as i32)
    },
    pay: |g, p, chosen| Ok(Some(p.exile(g, chosen))),
    words: |_, p| format!("Exile historic cards with total mana value {} or greater", p.n),
    ..PayRule::NOTHING
};

/// "You get an emblem with "Creatures you control have base power and toughness 9/9."" (CR 114.2, 613.4b).
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "The Capitoline Triad emblem",
    has_cost: false,
    text: "Creatures you control have base power and toughness 9/9.",
    statics: &[static_ability(Layer::PtSet, statics::your_creatures, statics::base_pt::<9, 9>, "Creatures you control have base power and toughness 9/9.")],
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[for_each_historic_card],
    abilities: &[ability(
        part(&EXILE_HISTORIC, 30),
        emblem,
        "Exile any number of historic cards from your graveyard with total mana value 30 or greater: You get an emblem with \"Creatures you control have base power and toughness 9/9.\"",
    )],
    ..oracle::THE_CAPITOLINE_TRIAD
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
