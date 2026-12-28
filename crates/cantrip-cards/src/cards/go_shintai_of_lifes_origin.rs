use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 colorless Shrine enchantment creature token (CR 111.1, 111.4).
pub static SHRINE_TOKEN: CardDef = CardDef {
    types: TypeSet::of(&[CardType::Enchantment, CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Shrine)
};

/// "Create a 1/1 colorless Shrine enchantment creature token."
fn create_a_shrine(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SHRINE_TOKEN, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{W}{U}{B}{R}{G}").and(TAP),
            effects::return_first_target_to_battlefield,
            "{W}{U}{B}{R}{G}, {T}: Return target enchantment card from your graveyard to the battlefield.",
        )
        .targets(&[targets::ENCHANTMENT_CARD_IN_YOUR_GRAVEYARD]),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_nontoken_of_subtype_you_control_enters::<{ lands::sub(Subtype::Shrine) }>),
            create_a_shrine,
            "Whenever Go-Shintai of Life's Origin or another nontoken Shrine you control enters, create a 1/1 colorless Shrine enchantment creature token.",
        ),
    ],
    ..oracle::GO_SHINTAI_OF_LIFES_ORIGIN
};

pub static EXTRA: &[&CardDef] = &[&SHRINE_TOKEN];
