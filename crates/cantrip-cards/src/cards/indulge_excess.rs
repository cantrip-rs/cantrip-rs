use cantrip_api::*;
use cantrip_mechanics::combat::create_attacking_of_your_choice;
use cantrip_mechanics::{delayed, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control attacks this turn, ..." The spell sets up its delayed ability for the turn (CR 603.7b).
fn indulge(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::this_turn(g, item, item.object);
    Ok(())
}

/// "Create a 1/1 green and white Citizen creature token that's tapped and attacking." (CR 508.4): its controller chooses what
/// it attacks, and it was never declared as an attacker, so it does not trigger the ability again.
fn citizen(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let citizen = g.card_id(&tokens::CITIZEN);
    create_attacking_of_your_choice(g, item.controller, item.object, citizen, 1, true)?;
    Ok(())
}

pub static INDULGE: CardDef = CardDef {
    spell: spell(&[], indulge),
    delayed: &[triggered(
        triggers::CREATURE_YOU_CONTROL_ATTACKS,
        citizen,
        "Whenever a creature you control attacks this turn, create a 1/1 green and white Citizen creature token that's tapped and attacking.",
    )],
    ..oracle::INDULGE
};

/// "Create a Treasure token for each creature you controlled that dealt combat damage to a player this turn." Each creature
/// counts once however often it dealt damage, judged as it was when it dealt it: a creature under your control then, though it
/// may have left since (the ruling).
fn excess(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut creatures: Vec<ObjectId> = g
        .history()
        .damage_dealt()
        .filter(|d| {
            d.combat
                && d.amount > 0
                && matches!(d.target, Target::Player(_))
                && d.controller == item.controller
                && d.chars(&*g).is(CardType::Creature)
        })
        .map(|d| d.source)
        .collect();
    creatures.sort_unstable();
    creatures.dedup();
    tokens::create(g, item.controller, &tokens::TREASURE, creatures.len() as u32)?;
    Ok(())
}

pub static EXCESS: CardDef = CardDef { spell: spell(&[], excess), ..oracle::EXCESS };

pub static CARD: CardDef = CardDef { split: Some((&INDULGE, &EXCESS)), ..oracle::INDULGE_EXCESS };

pub static EXTRA: &[&CardDef] = &[&INDULGE, &EXCESS, &tokens::CITIZEN, &tokens::TREASURE];
