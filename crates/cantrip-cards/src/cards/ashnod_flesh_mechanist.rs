use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::{effects, select, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever Ashnod attacks, you may sacrifice another creature. If you do, create a tapped Powerstone token." (CR 603.1, 608.2c,
/// 701.21a): the sacrifice is chosen as the ability resolves and may be declined; the Powerstone comes only if a creature was sacrificed.
fn sacrifice_another_creature_for_a_powerstone(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::may_sacrifice(g, item.controller, item.object, select::another_creature_permanents(select::up_to(1)))?.is_empty() {
        tokens::create_tapped_powerstone(g, item.controller)?;
    }
    Ok(())
}

/// The colorless 3/3 Zombie artifact creature token the second ability makes. Only Ashnod prints it, so it is defined here.
static ZOMBIE_3_3: CardDef = CardDef {
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    ..token!(Zombie)
};

/// "Create a tapped 3/3 colorless Zombie artifact creature token." (CR 111.1, 111.4): the cost has already exiled the creature card.
fn create_a_tapped_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped(g, item.controller, &ZOMBIE_3_3, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            sacrifice_another_creature_for_a_powerstone,
            "Whenever Ashnod attacks, you may sacrifice another creature. If you do, create a tapped Powerstone token.",
        ),
        ability(
            cost("{5}").and(exile_from_graveyard_of(1, filters::creature)),
            create_a_tapped_zombie,
            "{5}, Exile a creature card from your graveyard: Create a tapped 3/3 colorless Zombie artifact creature token.",
        ),
    ],
    ..oracle::ASHNOD_FLESH_MECHANIST
};

/// The Powerstone token the attack trigger makes, and the Zombie the activated ability makes.
pub static EXTRA: &[&CardDef] = &[&tokens::POWERSTONE, &ZOMBIE_3_3];
