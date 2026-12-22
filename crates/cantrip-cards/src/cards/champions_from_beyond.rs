use cantrip_api::*;
use cantrip_mechanics::{effects, pump, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create X 1/1 colorless Hero creature tokens": X is the X it was cast with, and 0 when it was put onto the battlefield some
/// other way (CR 107.3m); a triggered ability's `counted` is its source's X, read as it triggered.
fn create_x_heroes(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::HERO_1_1_COLORLESS, item.counted as u32)?;
    Ok(())
}

/// "Those creatures": the creatures just declared as attackers, fixed as the ability triggers (`TriggeredDef::members_of`), so
/// one put onto the battlefield attacking afterwards is not among them (CR 508.4).
fn declared_attackers(q: &dyn Query, _: Target) -> Vec<ObjectId> {
    q.state().attackers.iter().map(|a| a.id).collect()
}

/// "Those creatures get +4/+4 until end of turn" (CR 611.2c): each of them still on the battlefield, attacking or not (the ruling).
fn those_creatures_get_plus_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = g.event_objects(item).to_vec();
    instruction(g, |g| {
        for creature in creatures {
            pump(g, item.object, creature, 4, 4);
        }
    });
    Ok(())
}

/// "Light Party" and "Full Party" are flavor words: neither ability counts a party (CR 700.8), only the attackers (the ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, create_x_heroes, "When this enchantment enters, create X 1/1 colorless Hero creature tokens."),
        triggered(
            when_asked(EventMask::ATTACKERS_DECLARED, triggers::you_attack_with_at_least::<4>),
            effects::scry_then_draw::<2>,
            "Light Party \u{2014} Whenever you attack with four or more creatures, scry 2, then draw a card.",
        ),
        triggered(
            when_asked(EventMask::ATTACKERS_DECLARED, triggers::you_attack_with_at_least::<8>),
            those_creatures_get_plus_four,
            "Full Party \u{2014} Whenever you attack with eight or more creatures, those creatures get +4/+4 until end of turn.",
        )
        .members_of(declared_attackers),
    ],
    ..oracle::CHAMPIONS_FROM_BEYOND
};

pub static EXTRA: &[&CardDef] = &[&tokens::HERO_1_1_COLORLESS];
