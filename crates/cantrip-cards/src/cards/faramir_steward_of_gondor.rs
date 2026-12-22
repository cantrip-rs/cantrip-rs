use cantrip_api::*;
use cantrip_mechanics::{effects, monarch, tokens, triggers::{self, YOUR_END_STEP}};
use cantrip_oracle as oracle;

/// "Whenever a legendary creature you control with mana value 4 or greater enters" (CR 603.6a): the shared trigger for a creature
/// you control with mana value 4 or more, with the entering creature's legendary supertype checked on top of it.
fn legendary_creature_with_mana_value_four_or_more_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_you_control_with_mana_value_at_least::<4>(q, me, event)?;
    let Target::Object(creature) = fired.subject else { return None };
    q.chars(creature).supertypes.legendary.then_some(fired)
}

/// "Create two 1/1 white Human Soldier creature tokens" (CR 111.1): both made together under the trigger's controller.
fn create_two_human_soldiers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::HUMAN_SOLDIER, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, legendary_creature_with_mana_value_four_or_more_enters),
            effects::become_monarch,
            "Whenever a legendary creature you control with mana value 4 or greater enters, you become the monarch.",
        ),
        triggered(
            YOUR_END_STEP,
            create_two_human_soldiers,
            "At the beginning of your end step, if you're the monarch, create two 1/1 white Human Soldier creature tokens.",
        )
        .condition(monarch::you_are_the_monarch),
    ],
    ..oracle::FARAMIR_STEWARD_OF_GONDOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
