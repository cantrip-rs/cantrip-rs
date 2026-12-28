use cantrip_api::*;
use cantrip_mechanics::combat::create_attacking_of_your_choice;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever a nontoken creature you control attacks" (CR 508.3a): the shared matcher, about an attacker that is a card.
fn nontoken_creature_you_control_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_you_control_attacks(q, me, event)?;
    let Target::Object(attacker) = fired.subject else { return None };
    (!q.obj(attacker).token).then_some(fired)
}

/// "Create a 1/1 red Goblin creature token that's tapped and attacking" (CR 508.4): its controller chooses what it attacks, not
/// necessarily what the creature that attacked is attacking (the ruling).
fn goblin_tapped_and_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let goblin = g.card_id(&tokens::GOBLIN);
    create_attacking_of_your_choice(g, item.controller, item.object, goblin, 1, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, nontoken_creature_you_control_attacks),
            goblin_tapped_and_attacking,
            "Whenever a nontoken creature you control attacks, create a 1/1 red Goblin creature token that's tapped and attacking.",
        ),
        ability(SACRIFICE_THIS, effects::creatures_you_control_get::<0, 3>, "Sacrifice this enchantment: Creatures you control get +0/+3 until end of turn."),
    ],
    ..oracle::MARDU_ASCENDANCY
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];
