use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Until end of turn, Sarkhan becomes a legendary 4/4 red Dragon creature with flying, indestructible, and haste." (CR 205.1a, 205.4b,
/// 306.8): legendary is added if a copy effect made this permanent without it; not being a planeswalker, he keeps his loyalty when dealt damage. Nothing if
/// he has left the battlefield (CR 400.7).
fn become_a_dragon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let this = item.object;
    if g.is_on_battlefield(this) {
        let keywords = Keywords::of(&[Keyword::Flying, Keyword::Indestructible, Keyword::Haste]);
        let legendary = Supertypes { basic: false, legendary: true, snow: false, world: false };
        instruction(g, |g| {
            effects::become_only_red_dragon_creatures_4_4_until_end_of_turn(g, item, &[this], keywords);
            g.add_effect(this, this, EffectKind::AddSupertypes(legendary), Duration::EndOfTurn);
        });
    }
    Ok(())
}

/// "Draw two additional cards": the draw of the turn has been made (CR 504.1), so it is just two more.
fn draw_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)
}

fn discard_your_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.discard_hand(item.controller);
    Ok(())
}

fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Sarkhan, the Dragonspeaker emblem",
    has_cost: false,
    abilities: &[
        triggered(triggers::YOUR_DRAW_STEP, draw_two, "At the beginning of your draw step, draw two additional cards."),
        triggered(triggers::YOUR_END_STEP, discard_your_hand, "At the beginning of your end step, discard your hand."),
    ],
    text: "At the beginning of your draw step, draw two additional cards.\nAt the beginning of your end step, discard your hand.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            become_a_dragon,
            "+1: Until end of turn, Sarkhan becomes a legendary 4/4 red Dragon creature with flying, indestructible, and haste. (He doesn't lose loyalty while he's not a planeswalker.)",
        ),
        ability(loyalty(-3), effects::damage_first_target::<4>, "\u{2212}3: Sarkhan deals 4 damage to target creature.").targets(&[targets::CREATURE]),
        ability(
            loyalty(-6),
            emblem,
            "\u{2212}6: You get an emblem with \"At the beginning of your draw step, draw two additional cards\" and \"At the beginning of your end step, discard your hand.\"",
        ),
    ],
    ..oracle::SARKHAN_THE_DRAGONSPEAKER
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
