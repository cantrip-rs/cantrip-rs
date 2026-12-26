use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 red Wizard creature token with "{T}: Add {R}. Spend this mana only to cast a planeswalker spell." (CR 111.4, 106.6).
pub static WIZARD_TOKEN: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    abilities: &[mana_ability(TAP, add(Mana::R).only_for(ManaRestriction::PLANESWALKER_SPELLS), "{T}: Add {R}. Spend this mana only to cast a planeswalker spell.")],
    text: "{T}: Add {R}. Spend this mana only to cast a planeswalker spell.",
    ..token!(Wizard)
};

/// "Another target planeswalker you control" (CR 115.1, 109.5).
fn another_planeswalker_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::other_permanent_you_control_filter(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).is(CardType::Planeswalker))
}

fn create_a_wizard_token(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &WIZARD_TOKEN, 1)?;
    Ok(())
}

/// "−3: You draw X cards and Commodore Guff deals X damage to each opponent, where X is the number of planeswalkers you control." X is
/// counted once, as the ability resolves (CR 608.2h): Commodore Guff counts himself if he is still there.
fn draw_and_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let x = g.permanents_of(you).into_iter().filter(|&id| g.chars(id).is(CardType::Planeswalker)).count() as u32;
    g.draw(you, x);
    effects::damage_each_opponent(g, item, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            effects::put_counters_on_target::<{ CounterKind::Loyalty as usize }, 1>,
            "At the beginning of your end step, put a loyalty counter on another target planeswalker you control.",
        )
        .targets(&[target(another_planeswalker_you_control)]),
        ability(loyalty(1), create_a_wizard_token, "+1: Create a 1/1 red Wizard creature token with \"{T}: Add {R}. Spend this mana only to cast a planeswalker spell.\""),
        ability(loyalty(-3), draw_and_damage, "\u{2212}3: You draw X cards and Commodore Guff deals X damage to each opponent, where X is the number of planeswalkers you control."),
    ],
    ..oracle::COMMODORE_GUFF
};

pub static EXTRA: &[&CardDef] = &[&WIZARD_TOKEN];
