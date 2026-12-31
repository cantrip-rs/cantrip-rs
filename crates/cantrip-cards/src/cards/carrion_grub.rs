use cantrip_api::*;
use cantrip_mechanics::{effects, statics::itself, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "This creature gets +X/+0, where X is the greatest power among creature cards in your graveyard." (CR 613.4c, 208.1): the
/// creature cards in its controller's graveyard as they are now; a negative greatest power counts as 0 (CR 107.1b). It applies only on
/// the battlefield, as a static ability.
fn plus_greatest_power_among_creature_cards_in_your_graveyard(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let you = view.controller(source);
    let greatest = view
        .state()
        .graveyard_cards(you)
        .filter_map(|id| {
            let c = view.chars(id);
            c.is(CardType::Creature).then_some(c.power).flatten()
        })
        .max()
        .unwrap_or(0)
        .max(0);
    chars.power = chars.power.map(|v| v + greatest);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself,
        plus_greatest_power_among_creature_cards_in_your_graveyard,
        "This creature gets +X/+0, where X is the greatest power among creature cards in your graveyard.",
    )],
    abilities: &[triggered(THIS_ENTERS, effects::you_mill::<4>, "When this creature enters, mill four cards. (Put the top four cards of your library into your graveyard.)")],
    ..oracle::CARRION_GRUB
};
