use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::LANDFALL_ABOUT_THAT_LAND;
use cantrip_oracle as oracle;

/// "Landfall \u{2014} Whenever a land you control enters, put a +1/+1 counter on this creature. If that land is a Forest, put two
/// +1/+1 counters on this creature instead." (CR 122.1, 603.2): whether the land was a Forest is read from its last known
/// characteristics if it has left (CR 608.2h), the word read through this creature's own words (CR 612.2).
fn landfall(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(land) = item.subject
        && g.chars(land).has_subtype(g.words(item.object).subtype(Subtype::Forest))
    {
        effects::two_plus_one_counters_on_this(g, item)
    } else {
        effects::plus_one_counter_on_this(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        LANDFALL_ABOUT_THAT_LAND,
        landfall,
        "Landfall \u{2014} Whenever a land you control enters, put a +1/+1 counter on this creature. If that land is a Forest, put two +1/+1 counters on this creature instead.",
    )],
    ..oracle::ORAN_RIEF_HYDRA
};
