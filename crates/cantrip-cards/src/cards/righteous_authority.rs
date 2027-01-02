use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature gets +1/+1 for each card in its controller's hand." (CR 613.4c, layer 7c): the hand of the player who
/// controls the enchanted creature, counted whenever characteristics are computed. No enchanted creature, no bonus.
fn plus_one_for_each_card_in_enchanted_creatures_controllers_hand(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = view.state();
    let Some(creature) = state.obj(source).attached_to else { return };
    let n = state.zone(Zone::hand(state.obj(creature).controller)).len() as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

/// "At the beginning of the draw step of enchanted creature's controller" (CR 504.1, 603.2): fires on the draw step of the player
/// who controls the enchanted creature, and only then, about that player (`StackItem::subject`).
fn enchanted_creatures_controllers_draw_step(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::StepBegan { step } if *step == Step::Draw => {
            let active = q.state().turn.active;
            let creature = q.attached_to(source)?;
            if q.state().obj(creature).controller == active { Fired::about(Target::Player(active)) } else { None }
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        when(EventMask::STEP_BEGAN, enchanted_creatures_controllers_draw_step),
        effects::that_player_draws_an_additional_card,
        "At the beginning of the draw step of enchanted creature's controller, that player draws an additional card.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        plus_one_for_each_card_in_enchanted_creatures_controllers_hand,
        "Enchanted creature gets +1/+1 for each card in its controller's hand.",
    )],
    ..oracle::RIGHTEOUS_AUTHORITY
};
