use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers::{THIS_DIES, YOU_GAIN_LIFE}};
use cantrip_oracle as oracle;

/// "When this creature dies, create X 1/1 white Vampire creature tokens with lifelink, where X is its power." X is its power as
/// it last existed on the battlefield (CR 603.10a, 608.2h), counting the +1/+1 counters it had then.
fn create_vampires(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_equal_to_last_known_power(g, item, &tokens::VAMPIRE_LIFELINK, false)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            YOU_GAIN_LIFE,
            effects::plus_one_counter_on_this,
            "Whenever you gain life, put a +1/+1 counter on this creature.",
        ),
        triggered(
            THIS_DIES,
            create_vampires,
            "When this creature dies, create X 1/1 white Vampire creature tokens with lifelink, where X is its power.",
        ),
    ],
    ..oracle::ELENDAS_HIEROPHANT
};

pub static EXTRA: &[&CardDef] = &[&tokens::VAMPIRE_LIFELINK];
