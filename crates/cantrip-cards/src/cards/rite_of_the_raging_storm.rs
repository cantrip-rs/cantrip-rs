use cantrip_api::*;
use cantrip_mechanics::{effects, library::object_names, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// The 5/1 red Elemental creature token named Lightning Rager (CR 111.4), which has trample, haste and "At the beginning of the end step,
/// sacrifice this token.": the next end step of any player's turn (CR 513.1), and the ability is the token's own.
pub static LIGHTNING_RAGER: CardDef = CardDef {
    name: "Lightning Rager",
    has_cost: false,
    types: TypeSet::of(&[CardType::Creature]),
    subtypes: SubtypeSet::of(&[Subtype::Elemental]),
    colors: Some(ColorSet::of(Color::Red)),
    power: Some(5),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Trample, Keyword::Haste]),
    abilities: &[triggered(triggers::EACH_END_STEP, effects::sacrifice_self, "At the beginning of the end step, sacrifice this token.")],
    text: "Trample, haste\nAt the beginning of the end step, sacrifice this token.",
    ..CardDef::BLANK
};

/// "Creatures named Lightning Rager can't attack you or planeswalkers you control." (CR 201.2a, 508.1c): by the name a creature has,
/// whatever made it; one may still attack another player, a planeswalker of theirs, or a battle.
fn lightning_ragers_cant_attack_you(q: &dyn Query, asker: &Asker, attacker: ObjectId, target: Target) -> bool {
    !(object_names(q, attacker).contains(&LIGHTNING_RAGER.name) && statics::attacks_you_or_your_planeswalker(q, asker, target))
}

/// "That player creates a 5/1 red Elemental creature token named Lightning Rager" (CR 111.2): the player whose upkeep it is, who owns and
/// controls it.
fn that_player_creates_a_lightning_rager(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    tokens::create(g, player, &LIGHTNING_RAGER, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    attack_rules: &[lightning_ragers_cant_attack_you],
    abilities: &[triggered(
        triggers::EACH_PLAYERS_UPKEEP,
        that_player_creates_a_lightning_rager,
        "At the beginning of each player's upkeep, that player creates a 5/1 red Elemental creature token named Lightning Rager. It has trample, haste, and \"At the beginning of the end step, sacrifice this token.\"",
    )],
    ..oracle::RITE_OF_THE_RAGING_STORM
};

pub static EXTRA: &[&CardDef] = &[&LIGHTNING_RAGER];
