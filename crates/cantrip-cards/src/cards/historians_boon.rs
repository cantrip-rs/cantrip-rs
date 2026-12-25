use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

const ENCHANTMENT: u8 = CardType::Enchantment as u8;

/// "Whenever this enchantment or another nontoken enchantment you control enters" (CR 603.6a, 700.7): "nontoken" qualifies only the
/// other enchantment, so a token copy of this one triggers for itself as it enters.
fn this_or_another_nontoken_enchantment_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::this_enters(q, me.source, event).or_else(|| triggers::nontoken_you_control_enters::<ENCHANTMENT>(q, me, event))
}

/// "Whenever the final chapter ability of a Saga you control triggers" (CR 603.2, 715.2e): the chapter ability is put on the stack, or
/// was removed as it was put there for want of a target (CR 603.3d), having triggered all the same. This ability goes on the stack
/// above it, and resolves first, so the Angel is there before the chapter does anything.
fn final_chapter_ability_of_a_saga_you_control_triggers(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::TriggerOnStack { source: saga, ability, .. } = *event else { return None };
    if triggers::is_final_chapter_ability_of_a_saga_you_control(q, me, saga, ability) { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, this_or_another_nontoken_enchantment_you_control_enters),
            tokens::create_a_soldier,
            "Whenever this enchantment or another nontoken enchantment you control enters, create a 1/1 white Soldier creature token.",
        ),
        triggered(
            when_asked(EventMask::TRIGGER_ON_STACK, final_chapter_ability_of_a_saga_you_control_triggers),
            tokens::create_an_angel,
            "Whenever the final chapter ability of a Saga you control triggers, create a 4/4 white Angel creature token with flying and vigilance.",
        ),
    ],
    ..oracle::HISTORIANS_BOON
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER, &tokens::ANGEL];
