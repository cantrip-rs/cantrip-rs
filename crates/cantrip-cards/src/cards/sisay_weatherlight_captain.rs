use cantrip_api::*;
use cantrip_mechanics::statics::itself;
use cantrip_mechanics::{library, select, targets};
use cantrip_oracle as oracle;

/// "Sisay gets +1/+1 for each color among other legendary permanents you control" (CR 613.4c, 105.2): the colors, as the
/// layers make them, of the legendary permanents its controller controls other than Sisay, each color counted once however
/// many of them have it, a multicolored one counting each of its colors and a colorless one none - so at most +5/+5. Read
/// again whenever the layers are.
fn plus_one_per_color_among_other_legendaries(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = q.state();
    let you = q.controller(source);
    let colors = state
        .battlefield()
        .iter()
        .filter(|&&id| id != source && q.controller(id) == you && q.chars(id).supertypes.legendary)
        .fold(ColorSet::NONE, |set, &id| ColorSet(set.0 | q.chars(id).colors.0));
    let n = colors.iter().count() as i32;
    chars.power = chars.power.map(|power| power + n);
    chars.toughness = chars.toughness.map(|toughness| toughness + n);
}

/// "A legendary ... card" (CR 205.4a): a card with the legendary supertype, as it is in the library.
fn legendary(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).supertypes.legendary)
}

/// "With mana value less than `n`" (CR 202.3): each card's mana value read in the library, an {X} in its cost counting as 0
/// (CR 202.3e, and the card's ruling).
fn mana_value_less_than(q: &dyn Query, choice: &Choice, n: u32) -> Verdict {
    Verdict::each(choice, |card| q.mana_value(card) < n)
}

/// "{W}{U}{B}{R}{G}: Search your library for a legendary permanent card with mana value less than Sisay's power, put that card
/// onto the battlefield, then shuffle." Sisay's power is read as the ability resolves, or as it last existed on the battlefield
/// if Sisay has left it (CR 608.2h, 113.7a, and the card's ruling). A mana value is never negative, so a power of 0 or less
/// lets the search find nothing, exactly as "less than 0" would; the library is still searched (CR 701.23a) and shuffled.
/// The card found enters under the ability's controller's control.
fn search_for_a_smaller_legend(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = targets::power_or_last_known(g, item.object);
    let below = power.max(0) as u32;
    let rule = select::cards(select::up_to(1))
        .with(select::PERMANENT_CARD)
        .with(select::part(&(legendary as SelectFn), 0, ""))
        .with(select::part(&(mana_value_less_than as SelectFn), below, "with mana value less than {n}"))
        .called("legendary permanent");
    library::find_to_battlefield(g, item.controller, item.object, rule, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself,
        plus_one_per_color_among_other_legendaries,
        "Sisay gets +1/+1 for each color among other legendary permanents you control.",
    )],
    abilities: &[ability(
        cost("{W}{U}{B}{R}{G}"),
        search_for_a_smaller_legend,
        "{W}{U}{B}{R}{G}: Search your library for a legendary permanent card with mana value less than Sisay's power, put that card onto the battlefield, then shuffle.",
    )],
    ..oracle::SISAY_WEATHERLIGHT_CAPTAIN
};
