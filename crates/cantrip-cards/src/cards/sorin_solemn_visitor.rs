use cantrip_api::*;
use cantrip_mechanics::{card_types, effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Until your next turn, creatures you control get +1/+0 and gain lifelink." (CR 611.2a, 611.2c): the creatures controlled as it
/// resolves, and none that comes later.
fn plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let creatures: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for creature in creatures {
            g.add_effect(item.object, creature, EffectKind::Pump(1, 0), Duration::UntilNextTurnOf(you));
            g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords::of(&[Keyword::Lifelink])), Duration::UntilNextTurnOf(you));
        }
    });
    Ok(())
}

fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Sorin, Solemn Visitor emblem",
    has_cost: false,
    abilities: &[triggered(
        triggers::EACH_OPPONENTS_UPKEEP,
        effects::that_player_sacrifices::<{ card_types(&[CardType::Creature]) }>,
        "At the beginning of each opponent's upkeep, that player sacrifices a creature of their choice.",
    )],
    text: "At the beginning of each opponent's upkeep, that player sacrifices a creature of their choice.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), plus_one, "+1: Until your next turn, creatures you control get +1/+0 and gain lifelink."),
        ability(loyalty(-2), tokens::create_a_vampire_2_2_with_flying, "\u{2212}2: Create a 2/2 black Vampire creature token with flying."),
        ability(
            loyalty(-6),
            emblem,
            "\u{2212}6: You get an emblem with \"At the beginning of each opponent's upkeep, that player sacrifices a creature of their choice.\"",
        ),
    ],
    ..oracle::SORIN_SOLEMN_VISITOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::VAMPIRE_FLYING_2_2, &EMBLEM];
