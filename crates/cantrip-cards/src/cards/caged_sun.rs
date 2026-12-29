use cantrip_api::*;
use cantrip_mechanics::mana::aura_enters_choosing_a_color;
use cantrip_mechanics::statics::{plus_pt, your_creatures};
use cantrip_oracle as oracle;

/// "Creatures you control of the chosen color" (CR 613.4c), as the color layer made them.
fn your_creatures_of_the_chosen_color(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().chosen_color(q.linked_to(source)).is_some_and(|color| so_far.colors.has(color)) && your_creatures(q, source, affected, so_far)
}

/// "Whenever a land's ability causes you to add one or more mana of the chosen color" (CR 106.4): any ability of a land, whoever
/// controls it, once however much it adds. The land is asked as it last was if it is gone (CR 608.2h). Mana another permanent's
/// ability adds as a land is tapped, this one's too, is no land's.
fn a_lands_ability_adds_the_chosen_color(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let &Event::ManaAdded { source, player, produced } = event else { return None };
    let color = q.state().chosen_color(q.linked_to(asker))?;
    (player == asker.controller && produced.get(color.mana()) > 0 && source != ObjectId::NONE && q.chars(source).is(CardType::Land))
        .then(Fired::default)
}

/// "Add an additional one mana of that color."
fn add_one_more(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(color) = g.state().chosen_color(g.linked(item)) {
        g.add_mana(item.controller, color.mana(), 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(aura_enters_choosing_a_color),
    statics: &[static_ability(Layer::PtModify, your_creatures_of_the_chosen_color, plus_pt::<1, 1>, "Creatures you control of the chosen color get +1/+1.")],
    // A mana ability always, as it triggers "from mana being added to a player's mana pool" (CR 605.1b): it resolves at once (CR
    // 605.4a) when the land's ability is a mana ability (the ruling) and when it used the stack.
    abilities: &[triggered(
        when_asked(EventMask::MANA_ADDED, a_lands_ability_adds_the_chosen_color),
        add_one_more,
        "Whenever a land's ability causes you to add one or more mana of the chosen color, add an additional one mana of that color.",
    )
    .mana_ability(TriggeredMana::ChosenColor)],
    ..oracle::CAGED_SUN
};
