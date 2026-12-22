use cantrip_api::*;
use cantrip_mechanics::{effects, soulbond, statics, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // Soulbond (CR 702.95a): its pairing, made when either creature enters.
    abilities: &soulbond::SOULBOND,
    // The ability each creature of the pair has (CR 613.1f, 113.6): "Whenever an opponent casts a spell" (CR 603.2, 601.2i, the
    // spell cast by an opponent of its controller), a +1/+1 counter on this creature (CR 122.1), once for each such spell.
    delayed: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_spell),
        effects::plus_one_counter_on_this,
        "Whenever an opponent casts a spell, put a +1/+1 counter on this creature.",
    )],
    // "As long as Thundering Mightmare is paired with another creature, each of those creatures has ..." (CR 702.95b pairs them;
    // CR 613.1f, layer 6).
    statics: &[static_ability(
        Layer::Ability,
        soulbond::each_of_the_pair,
        statics::grant_delayed_ability,
        "As long as Thundering Mightmare is paired with another creature, each of those creatures has \"Whenever an opponent casts a spell, put a +1/+1 counter on this creature.\"",
    )],
    ..oracle::THUNDERING_MIGHTMARE
};
