use cantrip_api::*;
use cantrip_mechanics::{an_opponent_controls_more_lands, effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a tapped Vibranium token" (CR 111.10w): one tapped Vibranium artifact token under this creature's controller.
fn create_a_tapped_vibranium(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &tokens::VIBRANIUM, 1, true)?;
    Ok(())
}

/// "Legendary permanents you control gain indestructible until end of turn" (CR 611.2a, 702.12b): each legendary permanent this
/// ability's controller controls, as the ability resolves.
fn legendary_permanents_gain_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let legendary: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).supertypes.legendary).collect();
    // One instruction, whatever the number of legendary permanents (CR 608.2c).
    instruction(g, |g| {
        for id in legendary {
            effects::gain_indestructible_until_end_of_turn(g, item.object, id);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            create_a_tapped_vibranium,
            "When this creature enters, if an opponent controls more lands than you, create a tapped Vibranium token. (It's an artifact with indestructible and \"{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.\")",
        )
        .condition(an_opponent_controls_more_lands),
        ability(SACRIFICE_THIS, legendary_permanents_gain_indestructible, "Sacrifice this creature: Legendary permanents you control gain indestructible until end of turn."),
    ],
    ..oracle::DORA_MILAJE_ELITE
};

pub static EXTRA: &[&CardDef] = &[&tokens::VIBRANIUM];
