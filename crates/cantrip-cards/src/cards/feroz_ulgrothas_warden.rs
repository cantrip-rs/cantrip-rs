use cantrip_api::*;
use cantrip_mechanics::{effects, hand, targets, tokens};
use cantrip_oracle as oracle;

fn create_two_birds(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::BLUE_BIRD_1_1, 2)?;
    Ok(())
}

/// "0: Draw a card. You may put a permanent card with mana value 4 or less from your hand onto the battlefield." The card just
/// drawn is in the hand by then (CR 608.2c), and X is 0 in a hand (CR 107.3b).
fn draw_and_may_put(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    hand::may_put_onto_battlefield_judged(g, item.controller, item.object, |g, card| {
        targets::is_permanent_card(&g.chars(card)) && g.mana_value(card) <= 4
    })?;
    Ok(())
}

/// "Creature spells cost {2} more to cast" (CR 601.2f), for every player.
fn creature_spells_cost_more(q: &dyn Query, _: ObjectId, _: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Spell(spell) if q.chars(spell).is(CardType::Creature) => CostDelta::more(2),
        _ => CostDelta::NONE,
    }
}

/// The Feroz's Ban token: the characteristics of the Oracle card of that name (CR 111.11), its mana cost included.
pub static FEROZS_BAN: CardDef = CardDef {
    name: "Feroz's Ban",
    cost: mana("{6}"),
    types: TypeSet::of(&[CardType::Artifact]),
    cost_changes: &[creature_spells_cost_more],
    text: "Creature spells cost {2} more to cast.",
    ..CardDef::BLANK
};

fn create_ferozs_ban(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &FEROZS_BAN, 1, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), create_two_birds, "+2: Create two 1/1 blue Bird creature tokens with flying."),
        ability(
            loyalty(0),
            draw_and_may_put,
            "0: Draw a card. You may put a permanent card with mana value 4 or less from your hand onto the battlefield.",
        ),
        ability(
            loyalty(-7),
            create_ferozs_ban,
            "\u{2212}7: Create a Feroz's Ban token. (It's a {6} artifact with \"Creature spells cost {2} more to cast.\")",
        ),
    ],
    ..oracle::FEROZ_ULGROTHAS_WARDEN
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLUE_BIRD_1_1, &FEROZS_BAN];
