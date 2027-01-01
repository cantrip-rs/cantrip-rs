use cantrip_api::*;
use cantrip_mechanics::{keywords_they_have, targets};
use cantrip_mechanics::triggers::THIS_ENTERS_OR_ATTACKS;
use cantrip_oracle as oracle;

/// "Super-Adaptoid's power is equal to the number of legendary creatures you control" (CR 604.3, layer 7a): a
/// characteristic-defining ability, itself included while it is a legendary creature.
fn power_is_legendary_creatures(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let controller = q.state().obj(source).controller;
    let count = q
        .state()
        .battlefield()
        .iter()
        .filter(|&&id| q.state().obj(id).controller == controller && {
            let c = q.chars(id);
            c.is(CardType::Creature) && c.supertypes.legendary
        })
        .count();
    chars.power = Some(count as i32);
}

/// The keywords it compares, in the order its text names them.
const NAMED_KEYWORDS: [Keyword; 11] = [
    Keyword::Haste,
    Keyword::Flying,
    Keyword::FirstStrike,
    Keyword::DoubleStrike,
    Keyword::Deathtouch,
    Keyword::Indestructible,
    Keyword::Lifelink,
    Keyword::Menace,
    Keyword::Reach,
    Keyword::Trample,
    Keyword::Vigilance,
];

/// "Choose another target creature. If that creature has haste and Super-Adaptoid doesn't, put a haste counter on
/// Super-Adaptoid. Do the same for flying, first strike, double strike, deathtouch, indestructible, lifelink, menace, reach,
/// trample, and vigilance." Each keyword is judged in turn, as both are then (CR 608.2c), and each variant of it for itself. Nothing if the target is no longer
/// legal (CR 608.2b); a Super-Adaptoid that has left the battlefield gets no counters (CR 400.7).
fn adapt(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let me = item.object;
    for keyword in NAMED_KEYWORDS {
        for kind in keywords_they_have::listed_of(&g.chars(creature), Keywords::of(&[keyword])).counters(&[keyword]) {
            if kind.keyword().is_some_and(|given| !g.chars(me).keywords.has(given)) {
                g.add_counters(me, kind, 1);
            }
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(Layer::PtDefine, power_is_legendary_creatures, "Super-Adaptoid's power is equal to the number of legendary creatures you control.").lost_pt(0, 2)],
    abilities: &[triggered(THIS_ENTERS_OR_ATTACKS, adapt, "Whenever Super-Adaptoid enters or attacks, choose another target creature. If that creature has haste and Super-Adaptoid doesn't, put a haste counter on Super-Adaptoid. Do the same for flying, first strike, double strike, deathtouch, indestructible, lifelink, menace, reach, trample, and vigilance.")
        .targets(&[targets::OTHER_CREATURE])],
    ..oracle::SUPER_ADAPTOID
};
