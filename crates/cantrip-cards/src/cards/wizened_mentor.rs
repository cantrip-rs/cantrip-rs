use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 white Zombie creature token that Wizened Mentor makes (CR 111.4).
pub static ZOMBIE_1_1_WHITE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Zombie)
};

/// "Whenever an opponent activates an ability of a permanent that isn't a mana ability" (CR 602.2, 603.2, 605.1a): a permanent of
/// any type (CR 110.4), so not a card in a hand or a graveyard.
fn opponent_activates_ability_of_a_permanent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    const PERMANENT: &[CardType] =
        &[CardType::Artifact, CardType::Battle, CardType::Creature, CardType::Enchantment, CardType::Land, CardType::Planeswalker];
    triggers::opponent_activates_ability_of_a(q, me, event, PERMANENT)
}

fn create_a_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ZOMBIE_1_1_WHITE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ABILITY_ACTIVATED, opponent_activates_ability_of_a_permanent),
        create_a_zombie,
        "Whenever an opponent activates an ability of a permanent that isn't a mana ability, you create a 1/1 white Zombie creature token. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)],
    ..oracle::WIZENED_MENTOR
};

pub static EXTRA: &[&CardDef] = &[&ZOMBIE_1_1_WHITE];
