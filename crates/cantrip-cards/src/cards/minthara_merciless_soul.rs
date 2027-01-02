use cantrip_api::*;
use cantrip_mechanics::{effects, history, statics, triggers};
use cantrip_oracle as oracle;

/// "Creatures you control get +1/+0 for each experience counter you have" (CR 122.1, 613.4c): counted each time the layers are.
fn plus_one_power_per_experience_counter(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = q.state();
    let n = state.player(state.obj(source).controller).experience() as i32;
    chars.power = chars.power.map(|power| power + n);
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward_experience_counters("Minthara has ward {X}, where X is the number of experience counters you have."),
        triggered(
            triggers::YOUR_END_STEP,
            effects::get_an_experience_counter,
            "At the beginning of your end step, if a permanent you controlled left the battlefield this turn, you get an experience counter.",
        )
        .condition(history::disappear),
    ],
    statics: &[static_ability(
        Layer::PtModify,
        statics::your_creatures,
        plus_one_power_per_experience_counter,
        "Creatures you control get +1/+0 for each experience counter you have.",
    )],
    ..oracle::MINTHARA_MERCILESS_SOUL
};
