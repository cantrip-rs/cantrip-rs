use cantrip_api::*;
use cantrip_mechanics::combat::create_attacking_of_your_choice;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Goblins you control get +1/+0 and gain haste until end of turn." (CR 611.2c): the Goblins its controller controls as the
/// ability resolves, and none that arrives later (the ruling).
fn goblins_get_power_and_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        for id in effects::subtype_you_control_get(g, item, Subtype::Goblin, 1, 0) {
            effects::gain_until_end_of_turn(g, item.object, id, Keyword::Haste);
        }
    });
    Ok(())
}

/// "Create a 1/1 red Goblin creature token that's tapped and attacking." (CR 508.4): its controller chooses what it attacks.
fn goblin_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let goblin = g.card_id(&tokens::GOBLIN);
    create_attacking_of_your_choice(g, item.controller, item.object, goblin, 1, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{R}"), goblins_get_power_and_haste, "{1}{R}: Goblins you control get +1/+0 and gain haste until end of turn."),
        triggered(
            when_asked(EventMask::ATTACKS, triggers::this_attacks_having_attacked_with_total_power_six),
            goblin_attacking,
            "Pack tactics \u{2014} Whenever this creature attacks, if you attacked with creatures with total power 6 or greater this combat, create a 1/1 red Goblin creature token that's tapped and attacking.",
        ),
    ],
    ..oracle::BATTLE_CRY_GOBLIN
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];
