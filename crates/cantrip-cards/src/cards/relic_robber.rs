use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// The 0/1 colorless Goblin Construct artifact creature token with "This token can't block" and "At the beginning of your
/// upkeep, this token deals 1 damage to you." Relic Robber makes it for the player it dealt combat damage to.
pub static GOBLIN_CONSTRUCT: CardDef = CardDef {
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(0),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::CantBlock]),
    abilities: &[triggered(triggers::YOUR_UPKEEP, effects::source_deals_one_to_controller, "At the beginning of your upkeep, this token deals 1 damage to you.")],
    text: "This token can't block.\nAt the beginning of your upkeep, this token deals 1 damage to you.",
    ..token!(Goblin Construct)
};

/// "that player creates" a Goblin Construct: the player the combat damage was dealt to, read from the trigger's subject.
fn that_player_creates_a_construct(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    tokens::create(g, player, &GOBLIN_CONSTRUCT, 1)?;
    Ok(())
}

/// Haste is in the Oracle text. "Whenever this creature deals combat damage to a player, that player creates a 0/1 colorless
/// Goblin Construct artifact creature token with "This token can't block" and "At the beginning of your upkeep, this token
/// deals 1 damage to you."" The token is controlled by the player it was dealt to, not by you.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        that_player_creates_a_construct,
        "Whenever this creature deals combat damage to a player, that player creates a 0/1 colorless Goblin Construct artifact creature token with \"This token can't block\" and \"At the beginning of your upkeep, this token deals 1 damage to you.\"",
    )],
    ..oracle::RELIC_ROBBER
};

pub static EXTRA: &[&CardDef] = &[&GOBLIN_CONSTRUCT];
