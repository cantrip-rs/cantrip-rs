use cantrip_api::*;
use cantrip_mechanics::{effects, history, tokens, triggers};
use cantrip_oracle as oracle;

fn create_blood(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_blood(g, item.controller)
}

fn blood_token(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    q.obj(id).token && q.chars(id).has_subtype(Subtype::Blood)
}

/// "At the beginning of your end step, if you gained life this turn, create a Blood token." (CR 603.4, 119.3), on both faces.
const BLOOD_IF_YOU_GAINED_LIFE: AbilityDef =
    triggered(triggers::YOUR_END_STEP, create_blood, "At the beginning of your end step, if you gained life this turn, create a Blood token.")
        .condition(history::you_gained_life_this_turn);

pub static BACK: CardDef = CardDef {
    abilities: &[
        BLOOD_IF_YOU_GAINED_LIFE,
        ability(cost("{4}{B}"), effects::each_opponent_loses_life_you_gain_life::<2>, "{4}{B}: Each opponent loses 2 life and you gain 2 life."),
    ],
    ..oracle::BLOODSOAKED_REVELER
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        BLOOD_IF_YOU_GAINED_LIFE,
        ability(Cost::sacrifice(2, blood_token), effects::transform_self, "Sacrifice two Blood tokens: Transform this creature. Activate only as a sorcery.")
            .sorcery_speed(),
    ],
    back: Some(&BACK),
    ..oracle::RESTLESS_BLOODSEEKER
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
