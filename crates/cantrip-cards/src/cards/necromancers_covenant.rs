use cantrip_api::*;
use cantrip_mechanics::statics::{have_lifelink, your_of_subtype};
use cantrip_mechanics::{lands, library, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Exile all creature cards from target player's graveyard, then create a 2/2 black Zombie creature token for each card exiled
/// this way." (CR 406.2, 608.2c, 111.2): the cards leave together, each that reached exile is counted, and the tokens are made
/// together, yours.
fn exile_then_zombies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let creatures: Vec<ObjectId> = g.state().graveyard_cards(player).filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let exiled = g.exile_all(&creatures);
    g.end_sentence();
    let count = library::still_exiled(g, &exiled).len() as u32;
    tokens::create(g, item.controller, &tokens::ZOMBIE, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        exile_then_zombies,
        "When this enchantment enters, exile all creature cards from target player's graveyard, then create a 2/2 black Zombie creature token for each card exiled this way.",
    )
    .targets(&[targets::PLAYER])],
    statics: &[static_ability(Layer::Ability, your_of_subtype::<{ lands::sub(Subtype::Zombie) }>, have_lifelink, "Zombies you control have lifelink.")],
    ..oracle::NECROMANCERS_COVENANT
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
