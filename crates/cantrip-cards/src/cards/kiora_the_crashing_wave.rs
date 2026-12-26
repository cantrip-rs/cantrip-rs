use cantrip_api::*;
use cantrip_mechanics::{targets, tokens, triggers};
use cantrip_oracle as oracle;

/// Damage dealt to or by the permanent the effect is about (CR 615.1), combat damage or not.
const DAMAGE_DEALT_TO_AND_BY: GrantedPreventionDef = GrantedPreventionDef {
    hint: "prevents all damage dealt to and dealt by that permanent",
    damage: "damage",
    of_it: Some("to and dealt by it"),
    applies: |_, _, permanent, damage| damage.source == permanent || damage.target == Target::Object(permanent),
    portion: None,
    then: None,
    gain_prevented: false,
    text: "Until your next turn, prevent all damage that would be dealt to and dealt by target permanent an opponent controls.",
};

/// +1: "Until your next turn, prevent all damage that would be dealt to and dealt by target permanent an opponent controls."
/// (CR 615.1, 611.2a): the effect follows the permanent if another player gains control of it, and stays if Kiora leaves.
fn becalm(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let shield = EffectKind::Prevention { card: item.ability.card, index: 0, to: Target::None, shield: Shield::All };
    g.add_effect(item.object, permanent, shield, Duration::UntilNextTurnOf(item.controller));
    Ok(())
}

/// −1: "Draw a card. You may play an additional land this turn." (CR 121.1, 305.2)
fn draw_and_play_another_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 1);
    g.end_sentence();
    g.additional_land_plays(item, 1);
    Ok(())
}

/// −5: "You get an emblem with ..." (CR 114.2).
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Kiora, the Crashing Wave emblem",
    has_cost: false,
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        tokens::create_a_kraken,
        "At the beginning of your end step, create a 9/9 blue Kraken creature token.",
    )],
    text: "At the beginning of your end step, create a 9/9 blue Kraken creature token.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            becalm,
            "+1: Until your next turn, prevent all damage that would be dealt to and dealt by target permanent an opponent controls.",
        )
        .targets(&[targets::PERMANENT_AN_OPPONENT_CONTROLS]),
        ability(loyalty(-1), draw_and_play_another_land, "\u{2212}1: Draw a card. You may play an additional land this turn."),
        ability(
            loyalty(-5),
            emblem,
            "\u{2212}5: You get an emblem with \"At the beginning of your end step, create a 9/9 blue Kraken creature token.\"",
        ),
    ],
    granted_preventions: &[DAMAGE_DEALT_TO_AND_BY],
    ..oracle::KIORA_THE_CRASHING_WAVE
};

pub static EXTRA: &[&CardDef] = &[&tokens::KRAKEN, &EMBLEM];
