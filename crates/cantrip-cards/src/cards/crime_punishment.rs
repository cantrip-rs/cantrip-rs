use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature or enchantment card from an opponent's graveyard" (CR 115.1, 404.1): a card in the graveyard of a player other
/// than the controller that is a creature or an enchantment, still that card (CR 400.7). Crime prints it.
fn creature_or_enchantment_card_in_an_opponents_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_an_opponents_graveyard(q, asker, t)
        && t.object().is_some_and(|id| {
            let c = q.chars(id);
            c.is(CardType::Creature) || c.is(CardType::Enchantment)
        })
}

const CREATURE_OR_ENCHANTMENT_IN_AN_OPPONENTS_GRAVEYARD: TargetSpec = target(creature_or_enchantment_card_in_an_opponents_graveyard);

/// "Put target creature or enchantment card from an opponent's graveyard onto the battlefield under your control" (CR 110.2a):
/// the target still legal as it resolves (CR 608.2b) enters under the controller's control.
pub static CRIME: CardDef = CardDef {
    spell: spell(&[CREATURE_OR_ENCHANTMENT_IN_AN_OPPONENTS_GRAVEYARD], effects::return_targets_to_battlefield),
    ..oracle::CRIME
};

/// "Destroy each artifact, creature, and enchantment with mana value X" (CR 701.8a, 202.3): every artifact, creature, or enchantment
/// on the battlefield whose mana value is exactly X, destroyed at once (CR 101.4). A token has mana value 0, so X of 0 takes it.
fn destroy_each_artifact_creature_or_enchantment_with_mana_value_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = item.x as u32;
    let doomed: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let c = g.chars(id);
            (c.is(CardType::Artifact) || c.is(CardType::Creature) || c.is(CardType::Enchantment)) && g.mana_value(id) == x
        })
        .collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static PUNISHMENT: CardDef = CardDef {
    spell: spell(&[], destroy_each_artifact_creature_or_enchantment_with_mana_value_x),
    ..oracle::PUNISHMENT
};

pub static CARD: CardDef = CardDef { split: Some((&CRIME, &PUNISHMENT)), ..oracle::CRIME_PUNISHMENT };

pub static EXTRA: &[&CardDef] = &[&CRIME, &PUNISHMENT];
