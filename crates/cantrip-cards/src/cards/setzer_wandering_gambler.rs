use cantrip_api::*;
use cantrip_mechanics::{crew, lands, tokens, triggers};
use cantrip_oracle as oracle;

/// The Blackjack, "a legendary 3/3 colorless Vehicle artifact token with flying and crew 2" (CR 111.4, 205.4a): a Vehicle, so it is
/// a creature only once it is crewed (CR 301.7a).
pub static THE_BLACKJACK: CardDef = CardDef {
    name: "The Blackjack",
    has_cost: false,
    types: TypeSet::of(&[CardType::Artifact]),
    supertypes: Supertypes { basic: false, legendary: true, snow: false, world: false },
    subtypes: SubtypeSet::of(&[Subtype::Vehicle]),
    power: Some(3),
    toughness: Some(3),
    keywords: Keywords::of(&[Keyword::Flying]),
    abilities: &[crew::crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)")],
    text: "Flying\nCrew 2",
    ..CardDef::BLANK
};

fn create_the_blackjack(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &THE_BLACKJACK, 1, false)?;
    Ok(())
}

fn flip_a_coin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.flip_coin(item.controller);
    Ok(())
}

fn create_two_tapped_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, 2, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, create_the_blackjack,
            "When Setzer enters, create The Blackjack, a legendary 3/3 colorless Vehicle artifact token with flying and crew 2."),
        triggered(
            when_asked(EventMask::DAMAGE, triggers::subtype_you_control_deal_combat_damage_to_player::<{ lands::sub(Subtype::Vehicle) }>),
            flip_a_coin,
            "Whenever a Vehicle you control deals combat damage to a player, flip a coin."),
        triggered(when_asked(EventMask::COIN_FLIPPED, triggers::you_win_a_flip), create_two_tapped_treasures,
            "Whenever you win a coin flip, create two tapped Treasure tokens."),
    ],
    ..oracle::SETZER_WANDERING_GAMBLER
};

pub static EXTRA: &[&CardDef] = &[&THE_BLACKJACK, &tokens::TREASURE];
