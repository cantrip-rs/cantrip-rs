use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "You gain 3 life plus an additional 3 life for each additional {1}{G} you paid." (CR 119.3): one gain, the payments of the
/// optional additional cost being the spell's count (`item.kicked`).
fn gain_three_plus_three_for_each_payment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::gain_life(g, item, 3 + 3 * item.kicked as i32)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], gain_three_plus_three_for_each_payment),
    // "As an additional cost to cast this spell, you may pay {1}{G} any number of times." (CR 118.8, 601.2b): paid the way a
    // multikicker is, though the spell is not a kicked one.
    kicker: multikicker(mana("{1}{G}")),
    ..oracle::TASTE_OF_PARADISE
};
