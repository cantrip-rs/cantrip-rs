use cantrip_api::*;
use cantrip_mechanics::{combat, delayed, exile_target_until_leaves_effect, targets, triggers};
use cantrip_oracle as oracle;

fn copy_the_exiled_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let illusion = g.words(item.object).subtype(Subtype::Illusion);
    let copies: Vec<Copiable> = g.exiled_with(g.linked(item)).into_iter().map(|card| g.copiable_values(card).with_subtype(illusion)).collect();
    let tokens = combat::create_copies_tapped_and_attacking(g, item, &copies)?;
    delayed::at_end_of_combat_about(g, item, 0, &tokens);
    Ok(())
}

/// Flash (CR 702.8), and an exile that lasts until this creature leaves the battlefield (CR 610.3): if it has left already, nothing is
/// exiled. Each attack makes a tapped and attacking copy of the exiled card, an Illusion besides if it is a creature (CR 707.9b, 205.3d);
/// its controller chooses what it attacks (CR 508.4), and it is sacrificed at end of combat. A card that is no longer in exile is not copied.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            exile_target_until_leaves_effect,
            "When this creature enters, exile another target creature you control until this creature leaves the battlefield.",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL]),
        triggered(
            triggers::THIS_ATTACKS,
            copy_the_exiled_card,
            "Whenever this creature attacks, create a tapped and attacking token that's a copy of the exiled card, except it's an Illusion in addition to its other types. Sacrifice that token at end of combat.",
        ),
    ],
    delayed: &[delayed_trigger(delayed::sacrifice_created, "Sacrifice that token at end of combat.")],
    ..oracle::PHANTOM_STEED
};
