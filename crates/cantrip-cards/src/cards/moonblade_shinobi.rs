use cantrip_api::*;
use cantrip_mechanics::{ninjutsu::ninjutsu, tokens, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

/// The 1/1 blue Illusion creature token with flying that Moonblade Shinobi makes (CR 111.4). The Theorist's Illusion has no flying,
/// so this definition is its own.
pub static ILLUSION: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..token!(Illusion)
};

pub static EXTRA: &[&CardDef] = &[&ILLUSION];

/// "Whenever this creature deals combat damage to a player, create a 1/1 blue Illusion creature token with flying." (CR 510.2,
/// 603.2, 111.1): one token for the controller, as the ability resolves.
fn make_illusion(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ILLUSION, 1).map(|_| ())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ninjutsu(
            mana("{2}{U}"),
            "Ninjutsu {2}{U} ({2}{U}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)",
        ),
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            make_illusion,
            "Whenever this creature deals combat damage to a player, create a 1/1 blue Illusion creature token with flying.",
        ),
    ],
    ..oracle::MOONBLADE_SHINOBI
};
