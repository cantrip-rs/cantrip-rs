use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

const ENTER_TAPPED_FOR_RAD: Question = Question::new(
    "EnterTapped",
    "have this land enter tapped?",
    "If you do, you get two rad counters",
    "Enter tapped",
    "Enter untapped",
);

/// "You may have this land enter tapped. If you do, you get two rad counters." (CR 614.1d, 614.12a, 122.1i): asked as it enters,
/// also when an effect already puts it onto the battlefield tapped (CR 110.5d: it is neither tapped nor untapped before it is
/// there; the Stomping Ground ruling of 2018-10-05 asks its own entry choice then too).
fn may_enter_tapped_for_rad(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let you = entering.controller;
    if effects::ask_may(g, you, entering.object, Purpose::Ask(&ENTER_TAPPED_FOR_RAD))? {
        entering.tapped = true;
        g.give_rad(you, 2);
    }
    Ok(())
}

/// "This ability costs {1} less to activate for each rad counter you have." (CR 601.2f, 602.2b, 118.7a): generic mana only,
/// counted as the ability is activated.
fn less_per_rad_counter(q: &dyn Query, asker: &Asker, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(q.state().player(asker.controller).rad())
}

pub static CARD: CardDef = CardDef {
    enters: Some(may_enter_tapped_for_rad),
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{5}, {T}"), |g, item| effects::draw(g, item, 1), "{5}, {T}: Draw a card. This ability costs {1} less to activate for each rad counter you have.")
            .cost_change(less_per_rad_counter),
    ],
    ..oracle::MARIPOSA_MILITARY_BASE
};
