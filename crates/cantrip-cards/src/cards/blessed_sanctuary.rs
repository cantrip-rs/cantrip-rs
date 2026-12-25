use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Prevent all noncombat damage that would be dealt to you and creatures you control" (CR 615.1, 604.1): a prevention effect of
/// this static ability, while it is on the battlefield, of damage that is not combat damage and is dealt to its controller or to
/// a creature its controller controls. Combat damage is not prevented and neither is life loss (2020-06-23 rulings); damage to a
/// planeswalker you control is not prevented either, since the prevention names only you and your creatures.
fn noncombat_to_you_or_your_creatures(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    !d.combat
        && match d.target {
            Target::Player(player) => player == asker.controller,
            Target::Object(id) => q.is_on_battlefield(id) && q.controller(id) == asker.controller && q.chars(id).is(CardType::Creature),
            _ => false,
        }
}

/// "Create a 2/2 white Unicorn creature token" (CR 111.4), for each nontoken creature you control that enters.
fn create_a_unicorn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &UNICORN, 1)?;
    Ok(())
}

/// The 2/2 white Unicorn creature token. Blessed Sanctuary makes it; no other card makes it yet.
pub static UNICORN: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..token!(Unicorn)
};

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents all noncombat damage that would be dealt to you and creatures you control",
        applies: noncombat_to_you_or_your_creatures,
        amount: PreventionAmount::All,
        then: None,
    }],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::nontoken_you_control_enters::<{ triggers::CREATURE_TYPE }>),
        create_a_unicorn,
        "Whenever a nontoken creature you control enters, create a 2/2 white Unicorn creature token.",
    )],
    ..oracle::BLESSED_SANCTUARY
};

pub static EXTRA: &[&CardDef] = &[&UNICORN];
