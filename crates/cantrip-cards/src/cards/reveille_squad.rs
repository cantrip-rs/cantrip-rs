use cantrip_api::*;
use cantrip_mechanics::{effects, source_is_untapped, triggers};
use cantrip_oracle as oracle;

/// "You may untap all creatures you control." (CR 603.5, 701.26b): asked as the ability resolves, while at least one of them is
/// tapped, so that a yes does something.
fn you_may_untap_all_your_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let one_is_tapped = g.permanents_of(item.controller).into_iter().any(|id| g.obj(id).tapped && g.chars(id).is(CardType::Creature));
    if one_is_tapped && effects::ask_may(g, item.controller, item.object, Purpose::Untap)? {
        effects::untap_all_creatures_you_control(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::creature_attacks_you),
        you_may_untap_all_your_creatures,
        "Whenever one or more creatures attack you, if this creature is untapped, you may untap all creatures you control.",
    )
    .condition(source_is_untapped)
    .once_per_batch()],
    ..oracle::REVEILLE_SQUAD
};
