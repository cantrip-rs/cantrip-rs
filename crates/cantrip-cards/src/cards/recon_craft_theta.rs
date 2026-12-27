use cantrip_api::*;
use cantrip_mechanics::{crew::crew, tokens, triggers};
use cantrip_oracle as oracle;

/// The 0/0 blue Alien creature token (CR 111.4).
pub static ALIEN: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    ..token!(Alien)
};

/// "Create a 0/0 blue Alien creature token. Put a +1/+1 counter on it." (CR 704.3): the counter is put on each token made before
/// state-based actions are checked.
fn an_alien_with_a_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let made = tokens::create(g, item.controller, &ALIEN, 1)?;
    g.end_sentence();
    let puts: Vec<(ObjectId, CounterKind, i32)> = made.iter().map(|&alien| (alien, CounterKind::PlusOne, 1)).collect();
    g.add_counters_together(&puts);
    Ok(())
}

fn proliferate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.proliferate(item.controller, item.object)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, an_alien_with_a_counter, "When this Vehicle enters, create a 0/0 blue Alien creature token. Put a +1/+1 counter on it."),
        triggered(triggers::THIS_ATTACKS, proliferate, "Whenever this Vehicle attacks, proliferate."),
        crew(2, "Crew 2"),
    ],
    ..oracle::RECON_CRAFT_THETA
};

pub static EXTRA: &[&CardDef] = &[&ALIEN];
