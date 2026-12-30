use cantrip_api::*;
use cantrip_mechanics::{commander, effects, lands, statics, triggers};
use cantrip_oracle as oracle;

static RETURN: Question =
    Question::new("ReturnToBattlefield", "pay {cost} to return {subject} from your graveyard to the battlefield?", "", "Pay {cost}", "Leave it");

/// "Spirits you control get +1/+1 for each time you've cast your commander from the command zone this game." (CR 903.8, 613.4c)
fn plus_one_for_each_commander_cast(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let casts = commander::casts_of_your_commander(q.state(), q.history(), q.state().obj(source).controller) as i32;
    chars.power = chars.power.map(|v| v + casts);
    chars.toughness = chars.toughness.map(|v| v + casts);
}

/// "You may pay {2}{W}. If you do, return this card from your graveyard to the battlefield."
fn pay_to_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_pay_to_return_this_to_the_battlefield(g, item, cost("{2}{W}"), &RETURN, &[])
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::your_of_subtype::<{ lands::sub(Subtype::Spirit) }>,
        plus_one_for_each_commander_cast,
        "Spirits you control get +1/+1 for each time you've cast your commander from the command zone this game.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::of_subtype_you_control_enters::<{ lands::sub(Subtype::Spirit) }>),
        pay_to_return,
        "Whenever a Spirit you control enters, you may pay {2}{W}. If you do, return this card from your graveyard to the battlefield.",
    )
    // It returns this card from the graveyard, so it functions only there (CR 113.6m).
    .functions_in(IN_A_GRAVEYARD)],
    ..oracle::VANGUARD_OF_THE_RESTLESS
};
