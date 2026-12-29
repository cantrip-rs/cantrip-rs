use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

static SACRIFICE_IT: Question = Question::new("Sacrifice", "sacrifice The Falcon?", "", "Sacrifice", "Decline");

/// "you may sacrifice it" (CR 701.21a, 118.12): the cost is The Falcon itself, the one permanent the source may sacrifice here.
fn the_falcon_itself(_: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    id == asker.source
}

/// "Whenever The Falcon deals combat damage to a player, you may sacrifice it. When you do, return target creature card from your
/// graveyard to the battlefield." (CR 510.2, 603.12): the sacrifice is a choice the controller makes as the trigger resolves; a yes
/// puts the reflexive ability on the stack, its target chosen then (CR 603.3d), and a declined sacrifice leaves nothing to return.
fn you_may_sacrifice_it_when_you_do(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_pay_then_when_you_do(g, item, &CARD, Cost::sacrifice(1, the_falcon_itself), &SACRIFICE_IT)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            you_may_sacrifice_it_when_you_do,
            "Whenever The Falcon deals combat damage to a player, you may sacrifice it. When you do, return target creature card from your graveyard to the battlefield.",
        ),
        // "{4}{B}: Return this card from your graveyard to the battlefield tapped." (CR 113.6b): it functions only from the graveyard.
        ability(cost("{4}{B}"), effects::return_this_card_to_battlefield_tapped, "{4}{B}: Return this card from your graveyard to the battlefield tapped.")
            .from(ZoneKind::Graveyard),
        crew(2, "Crew 2"),
    ],
    delayed: &[delayed_trigger(
        effects::return_first_target_to_battlefield,
        "When you do, return target creature card from your graveyard to the battlefield.",
    )
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::THE_FALCON_AIRSHIP_RESTORED
};
