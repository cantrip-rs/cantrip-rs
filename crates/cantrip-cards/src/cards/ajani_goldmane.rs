use cantrip_api::*;
use cantrip_mechanics::{effects, statics, tokens};
use cantrip_oracle as oracle;

/// The white Avatar creature token (CR 111.4), whose size is its controller's life total (CR 604.3).
pub static AVATAR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    statics: &[characteristic_defining(
        Layer::PtDefine,
        statics::power_and_toughness_are_your_life_total,
        "This token's power and toughness are each equal to your life total.",
    )
    .lost_pt(0, 0)],
    ..token!(Avatar)
};

/// "Create a white Avatar creature token. It has ..." (CR 111.1, 111.2).
fn create_an_avatar(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &AVATAR, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::gain_life_amount::<2>, "+1: You gain 2 life."),
        ability(
            loyalty(-1),
            effects::plus_one_counter_on_each_creature_you_control_which_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Vigilance]).0 }>,
            "\u{2212}1: Put a +1/+1 counter on each creature you control. Those creatures gain vigilance until end of turn.",
        ),
        ability(
            loyalty(-6),
            create_an_avatar,
            "\u{2212}6: Create a white Avatar creature token. It has \"This token's power and toughness are each equal to your life total.\"",
        ),
    ],
    ..oracle::AJANI_GOLDMANE
};

pub static EXTRA: &[&CardDef] = &[&AVATAR];
