//! Economy, as the page shows it.
use super::*;
use a2_sim::ledger::{Source,Loss,MoneySource,MoneySink,Service};

/// The section of a story panel, if it has one.
fn section(story:&str)->Option<&str> {story.split(" class=\"economy\">").nth(1).map(|rest|rest.split("</section>").next().unwrap())}
/// One card of the section by its heading.
fn card<'a>(section:&'a str,heading:&str)->&'a str {
    section.split(&format!("<article class=\"econ\"><h3>{heading}</h3>")).nth(1).unwrap_or_else(||panic!("a card headed {heading}")).split("</article>").next().unwrap()
}
/// A world in which a little was made, caught, eaten, earned and spent.
fn busy()->SavedRun {
    let mut saved=fixture();
    saved.world.waters[0].tally.caught[1]=[5,0,0,0,0];saved.world.waters[0].tally.caught[3]=[0,0,0,0,1];
    saved.world.players[1].larder.tally=a2_sim::life::Tally {meals:1200,fed_days:9,days:10,cups:30,drinks:0,drunk_days:0,wasted:0,departures:0,departed_fed:0,departed_packed:0,spent_food:250,spent_drink:0,hosted:0,guested:0,hall_meals:0,sickened:0};
    saved.world.players[2].home.inn_paid=125;saved.world.players[3].home.rent_paid=500;
    let bought=event(&mut saved,"buy",vec![PlayerId(0)],100);saved.world.chronicle[bought.index()].value=100;
    saved.world.money_sinks=1000;
    let sold=event(&mut saved,"sell",vec![PlayerId(0)],100);saved.world.chronicle[sold.index()].value=40;
    saved.world.money_sources=400;
    saved.world.players[0].wallet+=40; saved.world.players[0].wallet-=100+25;
    saved.world.players[1].wallet-=250;saved.world.players[2].wallet-=125;saved.world.players[3].wallet+=360;saved.world.players[3].wallet-=500;
    saved.world.ledger.money_sources[MoneySource::Monster as usize]=360;saved.world.ledger.money_sources[MoneySource::ItemSales as usize]=40;
    for (sink,amount) in [(MoneySink::Goods,100),(MoneySink::Food,250),(MoneySink::Beds,125),(MoneySink::Rent,500),(MoneySink::Station,25)] {saved.world.ledger.money_sinks[sink as usize]=amount;}
    for (service,amount) in [(Service::Beds,125),(Service::Rent,500),(Service::Station,25)] {saved.world.ledger.services[service as usize]=amount;}
    let page=saved.content.items.iter().find(|item|item.kind==a2_content::ItemKind::Page).unwrap().id;
    let food=saved.content.items.iter().find(|item|item.kind==a2_content::ItemKind::Food).unwrap().id;
    let goods=&mut saved.world.ledger.items[page.index()];goods.sources[Source::Bought as usize]=1;goods.losses[Loss::Sold as usize]=1;goods.col_spent=100;goods.col_earned=40;
    let meals=&mut saved.world.ledger.items[food.index()];meals.sources[Source::Bought as usize]=1200;meals.losses[Loss::Eaten as usize]=1200;meals.col_spent=250;
    // Four pieces of a plain page-kind of rarity are made and used up, so the made count is the ledger's.
    let pages=&mut saved.world.ledger.items[page.index()];pages.sources[Source::Made as usize]=4;pages.losses[Loss::Used as usize]=4;
    saved.world.ledger.validate(&saved.world.ledger_holdings()).unwrap();
    saved
}

#[test]
fn a_world_in_which_nothing_changed_hands_has_no_economy_to_show() {
    let html=render(&fixture());
    assert!(!html.contains("class=\"economy\"")&&!html.contains("href=\"#economy\""));
}

#[test]
fn the_economy_is_a_chart_of_col_by_day_and_a_line_for_every_count_with_every_figure_in_the_text() {
    let saved=busy();
    let html=render(&saved);
    let sidebar=html.split("<aside class=\"world-sidebar\">").nth(1).unwrap().split("</aside>").next().unwrap();
    assert!(sidebar.contains("<a href=\"#economy\" data-chapter=\"economy\">Economy</a>")&&html.contains("<section id=\"economy\" class=\"economy\">"));
    let section=section(&html).expect("the economy section");
    assert!(unlinked(section).contains(&format!("The world began with {} col in its purses. 400 more came in and 1,000 went out for good;",grouped(saved.world.money_initial))),"{section}");
    // The chart: the col in circulation from the first day to this one, as one line with its figures in its title.
    let chart=section.split("<figure class=\"econ-chart\">").nth(1).expect("the economy opens on its chart").split("</figure>").next().unwrap();
    assert_eq!(chart.matches("<g class=\"econ-line\"").count(),1);
    assert!(chart.contains(&format!("<title>Col in circulation: day 0 {}, day 10 {}</title>",grouped(saved.world.money_initial),grouped(saved.world.money_initial-600))),"{chart}");
    assert!(!section.contains("The whole run"),"change over the days is drawn, so no second telling of the whole run is kept");
    // A row for each sort: its name, a bar as long as its share of the largest, and the count it came to.
    // Made, caught and eaten are each counted by rarity, and each row wears its rarity's colour.
    let rarity_of=|kind:a2_base::ids::ItemKindId|saved.content.items[kind.index()].rarity.name();
    let page=saved.content.items.iter().find(|item|item.kind==a2_content::ItemKind::Page).unwrap().id;
    let food=saved.content.items.iter().find(|item|item.kind==a2_content::ItemKind::Food).unwrap().id;
    let counted=|heading:&str,rarity:&str,count:&str|card(section,heading).split(&format!("<li data-rarity=\"{rarity}\"")).nth(1).is_some_and(|rest|rest.split("</li>").next().unwrap().ends_with(&format!("<b>{count}</b>")));
    assert!(counted("Crafted",rarity_of(page),"4"),"{section}");
    assert!(counted("Fish caught","common","5")&&counted("Fish caught","rare","1"));
    assert!(counted("Food and drink eaten",rarity_of(food),"1,200"),"{section}");
    for (heading,rarity) in [("Crafted",rarity_of(page)),("Fish caught","common"),("Food and drink eaten",rarity_of(food))] {
        assert!(card(section,heading).contains(&format!("<span class=\"bar-label\"><i aria-hidden=\"true\"></i>{rarity}</span><span class=\"bar-track\">")),"{heading} rows wear their rarity: {section}");
    }
    assert!(card(section,"Crafted").contains(&format!("title=\"{}, by the day it ended on: day 10 4\"",rarity_of(page))));
    assert!(!section.contains("<h3>Sold for col</h3>"),"a tally with nothing in it is left out");
    assert!(!section.contains("<h3>Where the col went</h3>")&&!section.contains("<h3>Where the col came from</h3>"),"the flow drawing tells where the col came from and went");
    // The flow: everything the col came from at the left and everything it went to at the right, a band each, coming to one sum.
    let flow=section.split("<figure class=\"econ-flow\">").nth(1).expect("the economy draws where its col flowed").split("</figure>").next().unwrap();
    let parts=[("goods","100"),("food","250"),("beds","125"),("rent","500"),("stations","25")];
    for (label,col) in parts {assert!(flow.contains(&format!("data-flow=\"sink\" data-category=\"{label}\"><title>{label}: {col} col (")),"{label} is a band of the flow: {flow}");}
    assert!(flow.contains("data-flow=\"start\"><title>held at the start: ")&&flow.contains("data-flow=\"held\"><title>still held: ")&&flow.contains("data-flow=\"source\"><title>item-sales: 40 col ("),"{flow}");
    assert_eq!(flow.matches("class=\"flow-band\"").count(),parts.len()+2+2,"a band for each way in and out, the purses' start and what is still held");
    // Invalid counters are rejected instead of being completed by a remainder.
    let mut short=saved.clone();short.world.ledger.money_sinks[MoneySink::Station as usize]+=1;
    assert!(std::panic::catch_unwind(||render(&short)).is_err());
    // A town's price for each stock is this week's figure beside its change since the first week, with every week's in words.
    let prices=card(section,"What one unit costs, by town");
    let markets=&saved.content.stock_markets;
    assert_eq!(prices.matches("class=\"price-move\"").count(),markets.len()*a2_base::Stock::ALL.len());
    let (town,stock)=(markets[0].location,a2_base::Stock::ALL[0]);
    let weeks=saved.world.stock_prices_by_week(town,stock).unwrap();
    assert_eq!(weeks.len(),2,"the fixture stands on day ten, in the second week");
    let said=format!("{} in {}, week by week: {}, {}",stock.name(),proper_name(&saved.content.locations[town.index()].name),weeks[0],weeks[1]);
    assert!(prices.contains(&format!("title=\"{said}\"")),"{prices}");
    assert!(prices.contains(&format!("\">{}</span><span class=\"price-move\">",weeks[1])));
    assert!(prices.contains(&format!("data-ref=\"l{}\"",town.0)),"a town is a link to its place");
    // The page stays one file with one script and says no figure in thousandths.
    assert_eq!(html.matches("<script").count(),1);
    assert!(!section.contains('‰')&&!section.contains("permille"));
    let style=Assets::built_in().style.as_str();
    for mode in ["--series-1: #2a78d6;","--series-1: #3987e5;"] {assert!(style.contains(mode),"the bar colours have a step for each of light and dark: {mode}");}
}

#[test]
fn a_rare_row_opens_the_followed_things_of_that_rarity_and_a_plainer_row_is_only_a_count() {
    use a2_analysis::economy::Counted;
    let mut saved=busy();
    let rare=saved.content.items.iter().find(|item|item.rarity==a2_content::ItemRarity::Rare).expect("the pack has a rare kind").id;
    // One making of a rare kind, followed, and counted as made.
    let made=event(&mut saved,"made",vec![PlayerId(0)],2*1440);
    saved.world.chronicle[made.index()].value=a2_sim::life::lots::made_value(a2_base::ids::RecipeId(0),Some(640),None);
    saved.world.lots.push(a2_sim::life::Lot {kind:rare,grade:2,count:1,origin:made,of:None});
    let flow=&mut saved.world.ledger.items[rare.index()];flow.sources[Source::Made as usize]=1;flow.losses[Loss::Used as usize]=1;
    saved.world.ledger.validate(&saved.world.ledger_holdings()).unwrap();
    let html=render(&saved);
    let section=section(&html).expect("the economy section");
    let crafted=Ref::Rare(Counted::Crafted,a2_content::ItemRarity::Rare).key();
    let caught=Ref::Rare(Counted::Caught,a2_content::ItemRarity::Rare).key();
    assert!(card(section,"Crafted").contains(&format!("data-ref=\"{crafted}\"")),"the rare row opens its list");
    assert!(card(section,"Fish caught").contains(&format!("data-ref=\"{caught}\"")));
    assert_eq!(card(section,"Crafted").matches("data-ref=\"t").count(),1,"only the rare row of the crafted count is a link");
    assert!(!card(section,"Fish caught").split("<li data-rarity=\"common\"").nth(1).unwrap().split("</li>").next().unwrap().contains("data-ref"),"a common row is only a count");
    // The list names the making, with a link to its sheet and to its maker.
    let list=unlinked(sheet_in(&html,&crafted));
    assert!(list.contains("1 of rare kind")||list.contains("of rare kind"),"{list}");
    let raw=sheet_in(&html,&crafted);
    assert!(raw.contains(&format!("data-ref=\"{}\"",Ref::Lot(a2_base::ids::LotId(0)).key()))&&raw.contains("made by")&&raw.contains(&format!("data-ref=\"{}\"",Ref::Player(PlayerId(0)).key())),"{raw}");
    // Nothing of the catch was followed, and the list says so.
    assert!(unlinked(sheet_in(&html,&caught)).contains("None of them was followed by name."));
}

#[test]
fn each_tab_has_the_economy_as_it_stood_at_its_moment() {
    let (mut saved,mut first,mut second)=two_floors();
    first.world.money_sinks=100;first.world.players[0].home.inn_paid=100;first.world.players[0].wallet-=100;first.world.ledger.money_sinks[MoneySink::Beds as usize]=100;first.world.ledger.services[Service::Beds as usize]=100;
    second.world.money_sinks=300;second.world.players[0].home.inn_paid=300;second.world.players[0].wallet-=300;second.world.ledger.money_sinks[MoneySink::Beds as usize]=300;second.world.ledger.services[Service::Beds as usize]=300;
    saved.world=second.world.clone();saved.floors=vec![first,second];
    let html=render(&saved);
    let (lower_guide,lower_story)=tab_panels(&html,"floor-1");let (upper_guide,upper_story)=tab_panels(&html,"floor-2");
    assert!(lower_story.contains("<section id=\"floor-1/economy\" class=\"economy\">")&&lower_guide.contains("href=\"#floor-1/economy\" data-chapter=\"floor-1/economy\""));
    assert!(upper_story.contains("<section id=\"floor-2/economy\" class=\"economy\">")&&upper_guide.contains("href=\"#floor-2/economy\" data-chapter=\"floor-2/economy\""));
    assert!(section(lower_story).unwrap().contains("data-flow=\"sink\" data-category=\"beds\"><title>beds: 100 col ("));
    // The later tab tells only the stretch since the floor before fell: its spending is the difference, and its chart starts where that floor fell, so nothing is told a second time.
    let upper=section(upper_story).unwrap();
    assert!(upper.contains("data-flow=\"sink\" data-category=\"beds\"><title>beds: 200 col (")&&!upper.contains("beds: 300 col"),"{upper}");
    assert!(upper.contains("<title>Col in circulation: day 5 1,700, day 9 1,500</title>")&&!upper.contains("day 0 "),"{upper}");
    assert!(upper.contains("When the floor before fell the purses held 1,700")&&!upper.contains("The world began with"),"{upper}");
    // The first floor fell on day five, in the first week, and the second on day nine, in the second.
    let weeks=|story:&str|card(section(story).unwrap(),"What one unit costs, by town").split("week by week: ").nth(1).unwrap().split('"').next().unwrap().split(", ").count();
    assert_eq!((weeks(lower_story),weeks(upper_story)),(1,2));
}

#[test]
fn daily_economies_are_shared_without_sharing_a_tabs_final_state_or_reading_its_future() {
    let mut saved=fixture();
    saved.root=std::env::temp_dir().join(format!("a2-report-economy-cache-{}",std::process::id()));
    std::fs::create_dir_all(saved.root.join("snapshots")).unwrap();
    let mut daily=crate::test_support::told_world(&saved.content,&saved.battle,saved.meta.seed);
    daily.run_until(SimTime(1440));
    crate::storage::write_snapshot(&saved.root.join("snapshots/d001.bin"),&daily).unwrap();
    // A snapshot at the tab's own minute is not an earlier point and must not be opened.
    std::fs::write(saved.root.join("snapshots/d003.bin"),b"not a snapshot").unwrap();
    let expected=a2_analysis::economy::economy(&daily,&saved.content);
    saved.world=daily.clone().into();saved.world.time=SimTime(3*1440);
    saved.world.players[0].wallet-=25;saved.world.players[0].home.inn_paid+=25;saved.world.money_sinks+=25;
    saved.world.ledger.money_sinks[MoneySink::Beds as usize]+=25;saved.world.ledger.services[Service::Beds as usize]+=25;
    let snapshots=Arc::new(super::super::economy::DailyEconomies::default());
    let early=Ctx::new(&saved,Standings::new(&saved),biographies(&saved,&history::significance_scores(&saved.world,&saved.content))).with_economy_snapshots(snapshots.clone());
    let moments=early.economy_moments();
    assert_eq!(moments.iter().map(|moment|moment.minute).collect::<Vec<_>>(),[0,1440,4320]);
    assert_eq!(moments[1].economy,expected);
    assert_eq!(moments[2].economy.held,expected.held-25);
    // The shared reduction survives a later tab without decoding the day again.
    std::fs::remove_file(saved.root.join("snapshots/d001.bin")).unwrap();
    let mut later=saved.clone();later.world.time=SimTime(4*1440);
    later.world.players[0].wallet-=75;later.world.players[0].home.inn_paid+=75;later.world.money_sinks+=75;
    later.world.ledger.money_sinks[MoneySink::Beds as usize]+=75;later.world.ledger.services[Service::Beds as usize]+=75;
    let invalid=Ctx::new(&later,Standings::new(&later),biographies(&later,&history::significance_scores(&later.world,&later.content))).with_economy_snapshots(snapshots.clone());
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||invalid.economy_moments())).is_err(),"an invalid checkpoint fails when a later tab needs it");
    std::fs::remove_file(saved.root.join("snapshots/d003.bin")).unwrap();
    let late=Ctx::new(&later,Standings::new(&later),biographies(&later,&history::significance_scores(&later.world,&later.content))).with_economy_snapshots(snapshots);
    let later_moments=late.economy_moments();
    assert_eq!(later_moments.iter().map(|moment|moment.minute).collect::<Vec<_>>(),[0,1440,5760]);
    assert!(Arc::ptr_eq(&moments[1],&later_moments[1]));
    assert_eq!(later_moments[2].economy.held,expected.held-100);
    // A run's states never go missing, so a render that finds none is a run without them: the file that kept their reductions goes too.
    std::fs::remove_file(saved.root.join("economy-days.bin")).unwrap();
    let another_render=Ctx::new(&later,Standings::new(&later),biographies(&later,&history::significance_scores(&later.world,&later.content)));
    assert_eq!(another_render.economy_moments().len(),2,"a new render reads its own available checkpoints");
    std::fs::remove_dir_all(saved.root).unwrap();
}

/// A run with one stored day and a tab that ends on day three, in a directory of its own.
fn run_with_a_stored_day(name:&str)->(SavedRun,a2_analysis::economy::Economy) {
    let mut saved=fixture();
    saved.root=std::env::temp_dir().join(format!("a2-report-economy-{name}-{}",std::process::id()));
    std::fs::create_dir_all(saved.root.join("snapshots")).unwrap();
    let mut daily=crate::test_support::told_world(&saved.content,&saved.battle,saved.meta.seed);
    daily.run_until(SimTime(1440));
    crate::storage::write_snapshot(&saved.root.join("snapshots/d001.bin"),&daily).unwrap();
    saved.world=daily.clone().into();saved.world.time=SimTime(3*1440);
    let expected=a2_analysis::economy::economy(&daily,&saved.content);
    (saved,expected)
}
fn minutes(saved:&SavedRun)->Vec<u32> {
    let ctx=Ctx::new(saved,Standings::new(saved),biographies(saved,&history::significance_scores(&saved.world,&saved.content)));
    ctx.economy_moments().iter().map(|moment|moment.minute).collect()
}

#[test]
fn a_runs_daily_economies_are_kept_for_its_next_render_only_by_the_build_that_made_them() {
    let (saved,expected)=run_with_a_stored_day("kept");
    let file=saved.root.join("economy-days.bin");
    assert_eq!(minutes(&saved),[0,1440,4320]);
    assert!(file.exists(),"decoding a day leaves its reduction in the run");
    let ours=std::fs::read(&file).unwrap();
    // With the state gone, only the file can still say what the day held.
    std::fs::remove_file(saved.root.join("snapshots/d001.bin")).unwrap();
    assert_eq!(minutes(&saved),[0,1440,4320],"a later render reads the file and not the state");
    // Another build's reductions are code's output, so none of them is taken.
    let (_,reductions)=postcard::take_from_bytes::<String>(&ours).unwrap();
    std::fs::write(&file,[postcard::to_allocvec(&"another build".to_owned()).unwrap().as_slice(),reductions].concat()).unwrap();
    assert_eq!(minutes(&saved),[0,4320],"a file another build wrote tells nothing");
    let mut daily=crate::test_support::told_world(&saved.content,&saved.battle,saved.meta.seed);
    daily.run_until(SimTime(1440));
    crate::storage::write_snapshot(&saved.root.join("snapshots/d001.bin"),&daily).unwrap();
    assert_eq!(minutes(&saved),[0,1440,4320]);
    assert_eq!(std::fs::read(&file).unwrap(),ours,"this build writes its own over it, as it wrote it before");
    let ctx=Ctx::new(&saved,Standings::new(&saved),biographies(&saved,&history::significance_scores(&saved.world,&saved.content)));
    assert_eq!(ctx.economy_moments()[1].economy,expected);
    std::fs::remove_dir_all(saved.root).unwrap();
}

#[test]
fn a_damaged_economy_file_stops_the_render_and_names_itself() {
    let (saved,_)=run_with_a_stored_day("damaged");
    minutes(&saved);
    let file=saved.root.join("economy-days.bin");
    let ours=std::fs::read(&file).unwrap();
    std::fs::write(&file,&ours[..ours.len()-3]).unwrap();
    let stopped=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||minutes(&saved))).expect_err("a half-written file is not read as a short one");
    let said=stopped.downcast_ref::<String>().cloned().unwrap_or_default();
    assert!(said.contains("economy-days.bin is damaged"),"{said}");
    std::fs::remove_dir_all(saved.root).unwrap();
}

#[test]
fn measuring_render_costs_keeps_the_report_output_exact() {
    let saved=busy();
    let expected=compact_render(&saved);
    let (measured,timings)=super::super::render_with_timings(&saved,Assets::built_in());
    assert_eq!(measured,expected);
    for cost in [timings.tabs,timings.progression,timings.chapters,timings.pages,timings.daily_snapshots,timings.templates,timings.fight_telling,timings.library,timings.document,timings.fragments] {
        assert!(cost<=timings.total,"a render's phase must fit in its total time");
    }
    assert_eq!(compact_render(&saved),expected,"the measured render does not affect the next report");
}
