# Judges a cheaper profile by the trust rule (experiments/trust/README.md).
#
#   awk -F'\t' -v titles="levels deaths" -v worse="-1 1" -f scripts/trust.awk worlds.tsv
#
# A row is profile, arm, seed, the measures in the order of titles, and the simulation's microseconds. worse says which
# way is worse for each: -1 fewer, 1 more, 0 neither. Arms named control-* are averaged with `unchanged`, so that a change is
# not measured from one lucky run.
function interval(profile, name, m,   n,s,d,sum,square) {
  n=sum=square=0
  for (s in seeds) if ((profile,name,s,m) in at && (profile,s,m) in control) {d=at[profile,name,s,m]-control[profile,s,m]/controls[profile,s,m]; n++; sum+=d; square+=d*d}
  found=n; mean=n?sum/n:0; error=n>1?sqrt((square-n*mean*mean)/(n-1)/n):0
  limit=n in student?student[n]:2; clear=n>1&&mean!=0&&(mean<0?-mean:mean)>=limit*error
}
BEGIN {
  measures=split(titles, title, " "); split(worse, bad, " ")
  # Two-sided 95 percent points of the t distribution, by the number of pairs.
  student[2]=12.706; student[3]=4.303; student[4]=3.182; student[5]=2.776; student[6]=2.571; student[7]=2.447; student[8]=2.365
  student[9]=2.306; student[10]=2.262; student[11]=2.228; student[12]=2.201; student[13]=2.179; student[14]=2.160; student[15]=2.145; student[16]=2.131
}
{seeds[$3]; if (!($2 in known)) {known[$2]; names[++arms]=$2}; for (m=1;m<=measures;m++) {at[$1,$2,$3,m]=$(3+m); if ($2 ~ /^(unchanged$|control-)/) {control[$1,$3,m]+=$(3+m); controls[$1,$3,m]++}} time[$1]+=$(4+measures); worlds[$1]++}
END {
  print "measure\tchange\treference\t±\tclear\taccelerated\t±\tclear\tagrees"
  for (m=1;m<=measures;m++) {
    tested=agree=0; promoted=""
    for (a=1;a<=arms;a++) {
      name=names[a]; if (name ~ /^(unchanged$|control-)/) continue
      interval("reference",name,m); rm=mean; re=error*limit; rc=clear
      interval("accelerated",name,m); same=(rm>0)==(mean>0)&&mean!=0
      if (rc) {tested++; agree+=same; if (clear&&rm*bad[m]>0&&mean*bad[m]<0) promoted=promoted" "name}
      printf "%s\t%s\t%.1f\t%.1f\t%s\t%.1f\t%.1f\t%s\t%s\n",title[m],name,rm,re,rc?"yes":"-",mean,error*limit,clear?"yes":"-",rc?(same?"yes":"NO"):"-"
    }
    verdict[m]=sprintf("%s: %d clear effects, %d agree, false promotions:%s: %s",title[m],tested,agree,promoted==""?" none":promoted, tested<5?"not tested":agree*5>=tested*4&&promoted==""?"trusted":"NOT trusted")
  }
  print ""
  for (m=1;m<=measures;m++) print verdict[m]
  printf "simulation time a world: reference %.1f s, accelerated %.1f s\n",time["reference"]/worlds["reference"]/1e6,time["accelerated"]/worlds["accelerated"]/1e6
}
